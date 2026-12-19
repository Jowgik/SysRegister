//! The head store over S3 with Object Lock (design.md section 8; design-gates.md gate 16; founder-rulings.md#hash-and-seal R9),
//! against a MinIO the test's runner starts in a container of its own. The runner gives the store its environment
//! (`AWS_ENDPOINT_URL`, `AWS_REGION`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`); each test makes its own bucket with Object
//! Lock enabled, so no test reads another's heads. No AWS account is touched. A test's name starts with its bar
//! (docs/design/core-rules.md). Bar 12 is not applicable before the first release; bar 13, the mutant run, is not run (the
//! founder: "ok. keep mutation test out till I allow."). Each check returns `Result<(), String>`; no assert macro (clippy.toml).
//! The history builder is the one of `sealing.rs`, which this change does not edit.

use aws_config::BehaviorVersion;
use support::row::want_coded;
use aws_sdk_s3::Client;
use aws_sdk_s3::config::{Credentials, Region};
use aws_sdk_s3::error::SdkError;
use aws_sdk_s3::primitives::ByteStream;
use base::id::{self, Uuid};
use base::leaf::{Domain, Field};
use ed25519_dalek::VerifyingKey;
use seal::block::{Block, Stored};
use seal::head::{Anchored, Head, HeadSource, SignedHead};
use seal::leaves::Leaves;
use seal::refusal::Refusal;
use seal::table::Table;
use seal::tip::Tip;
use seal::verify::{Chain, Finding};
use seal::wall_root::WallRoot;
use seal::written::Written;
use sealer::s3::{Held, S3Heads, Trust, https_client};
use sealer::signing::{Outcome, Sealer};
use sealer::store::{HeadWriter, MemoryHeads};
use std::convert::Infallible;
use std::fmt::Debug;
use std::future::Future;
use std::time::{Duration, Instant};

const SEED: [u8; 32] = [7_u8; 32];

fn run<T>(work: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().map_err(|failed| format!("a runtime: {failed}"))?;
    runtime.block_on(work)
}

fn fine<T>(what: &str, got: Result<T, Refusal>) -> Result<T, String> {
    got.map_err(|refusal| format!("{what}: refused {refusal:?} ({})", refusal.code()))
}

fn sealer(wall: Uuid) -> Sealer {
    Sealer::for_wall(wall, SEED)
}

fn wall_root() -> Result<[u8; 32], String> {
    fine("an empty wall's root", WallRoot::new()).map(|tree| tree.root())
}

fn leaf(number: i64) -> Result<[u8; 32], String> {
    Domain::Record.leaf(&[Field::Int(number)]).map_err(|refusal| format!("a leaf: {refusal:?}"))
}

/// Commits 1 to `commits` of `wall`; every commit after `forked_after` is written otherwise, by `salt`.
fn history(wall: Uuid, commits: i64, forked_after: i64, salt: i64) -> Result<Vec<Block>, String> {
    let mut tip = Tip::new(wall);
    let mut blocks = Vec::new();
    for commit in 1..=commits {
        let base = commit.saturating_mul(1000).saturating_add(if commit <= forked_after { 0 } else { salt });
        let leaves = fine("leaves", Leaves::parse(vec![leaf(base)?, leaf(base.saturating_add(1))?]))?;
        let (block, next) = fine("a block", tip.seal(&Written::of(Table::Transactions, leaves), wall_root()?))?;
        tip = next;
        blocks.push(block);
    }
    Ok(blocks)
}

fn stored(blocks: &[Block]) -> Vec<Stored> {
    blocks.iter().cloned().map(Block::stored).collect()
}

/// The sealer's signed heads of a wall's `commits` commits, written otherwise by `salt` when it is not 0.
fn heads(signer: &Sealer, wall: Uuid, commits: i64, salt: i64) -> Result<Vec<SignedHead>, String> {
    let forked_after = if salt == 0 { commits } else { 0 };
    history(wall, commits, forked_after, salt)?.iter().map(|block| fine("a signed head", signer.sign(&Head::of(block)))).collect()
}

fn nth(heads: &[SignedHead], index: usize) -> Result<SignedHead, String> {
    heads.get(index).cloned().ok_or_else(|| format!("no head at index {index}"))
}

fn status<E>(failed: &SdkError<E>) -> Option<u16> {
    failed.raw_response().map(|response| response.status().as_u16())
}

/// What the test trusts: the one certificate of the PEM file `HEAD_STORE_CA_FILE` names (the runner's MinIO certificate, made for
/// the run), and no other root; the operating system's roots when the runner serves plain HTTP. Verification is never off.
fn trust() -> Result<Trust, String> {
    Trust::from_env().map_err(|unconfigured| format!("the trust: {unconfigured:?}"))
}

/// A client of the test's own, as the environment gives it: it is not the store's, so a thing tried with it is tried raw.
async fn raw() -> Result<Client, String> {
    let shared = aws_config::defaults(BehaviorVersion::latest()).http_client(fine("an HTTPS client", https_client(&trust()?))?).load().await;
    let config = aws_sdk_s3::config::Builder::from(&shared).force_path_style(true).build();
    Ok(Client::from_conf(config))
}

/// A client for a place nothing listens at.
fn dead() -> Client {
    let config = aws_sdk_s3::Config::builder()
        .behavior_version(BehaviorVersion::latest())
        .region(Region::new("us-east-1"))
        .endpoint_url("http://127.0.0.1:1")
        .credentials_provider(Credentials::new("test", "test", None, None, "the test's own"))
        .force_path_style(true)
        .http_client(aws_smithy_http_client::Builder::new().build_http())
        .build();
    Client::from_conf(config)
}

/// A bucket of its own with Object Lock enabled, the raw client that made it, and a store over it.
#[derive(Debug)]
struct Lab {
    raw: Client,
    bucket: String,
    store: S3Heads,
}

async fn lab(key: VerifyingKey) -> Result<Lab, String> {
    let raw = raw().await?;
    let bucket = format!("heads-{}", id::issue().simple());
    let _made = raw.create_bucket().bucket(&bucket).object_lock_enabled_for_bucket(true).send().await.map_err(|failed| format!("a bucket with Object Lock: {failed:?}"))?;
    let store = S3Heads::connect(key, bucket.clone(), 1, &trust()?).await.map_err(|refusal| format!("a store: {refusal:?}"))?;
    Ok(Lab { raw, bucket, store })
}

/// Every entry under a wall: its key and version, newest first, and the delete markers' count.
async fn entries(lab: &Lab, wall: Uuid) -> Result<(Vec<(String, String)>, usize), String> {
    let prefix = format!("heads/{}/", wall.hyphenated());
    let listed = lab.raw.list_object_versions().bucket(&lab.bucket).prefix(prefix).send().await.map_err(|failed| format!("a listing: {failed:?}"))?;
    let versions = listed.versions().iter().filter_map(|version| Some((version.key()?.to_string(), version.version_id()?.to_string()))).collect();
    Ok((versions, listed.delete_markers().len()))
}

async fn put(lab: &mut Lab, head: SignedHead) -> Result<(), String> {
    fine("a head written", lab.store.write_head(head).await)
}

async fn held(lab: &Lab, wall: Uuid, number: i64) -> Result<SignedHead, String> {
    match fine("a head read", lab.store.at(wall, number).await)? {
        Held::Present(head) => Ok(head),
        Held::Absent => Err(format!("no head at number {number}")),
    }
}

async fn latest(source: &impl HeadSource, wall: Uuid) -> Result<Anchored, String> {
    fine("the latest head", source.latest(wall).await)
}

#[test]
fn immutable_a_written_head_is_neither_replaced_nor_deleted_by_the_store_itself() -> Result<(), String> {
    run(async {
        let wall = id::issue();
        let signer = sealer(wall);
        let mut lab = lab(signer.key()).await?;
        let written = heads(&signer, wall, 3, 0)?;
        for head in &written {
            put(&mut lab, head.clone()).await?;
        }
        let (versions, markers) = entries(&lab, wall).await?;
        if versions.len() != 3 || markers != 0 {
            return Err(format!("three heads are not three objects: {} versions, {markers} markers", versions.len()));
        }
        for (key, version) in &versions {
            // An overwrite that asks for a key that is not there: the key is there, the store refuses.
            let replace = lab.raw.put_object().bucket(&lab.bucket).key(key).body(ByteStream::from_static(b"forged")).if_none_match("*").send().await;
            match replace {
                Err(failed) if status(&failed) == Some(412) => {}
                Err(other) => return Err(format!("a conditional overwrite of {key}: want 412, got {other:?}")),
                Ok(_written) => return Err(format!("a conditional overwrite of {key} was taken")),
            }
            // A delete of the written version, under the compliance lock: refused (MinIO answers 400 "Object is WORM protected", AWS 403).
            let delete = lab.raw.delete_object().bucket(&lab.bucket).key(key).version_id(version).send().await;
            match delete {
                Err(failed) if status(&failed) == Some(400) || status(&failed) == Some(403) => {}
                Err(other) => return Err(format!("a delete of {key}: want 400 (MinIO, WORM protected) or 403 (S3, AccessDenied), got {other:?}")),
                Ok(_deleted) => return Err(format!("a delete of {key} was taken")),
            }
        }
        // What a bucket cannot refuse without a policy of its own (the second account's): a version put over a key without the
        // condition, and a delete marker. Neither changes what the store reads.
        for (key, _version) in &versions {
            let over = lab.raw.put_object().bucket(&lab.bucket).key(key).body(ByteStream::from_static(b"forged")).send().await;
            let _taken = over.map_err(|failed| format!("an unconditional put: {failed:?}"))?;
            let marker = lab.raw.delete_object().bucket(&lab.bucket).key(key).send().await;
            let _marked = marker.map_err(|failed| format!("a delete without a version: {failed:?}"))?;
        }
        for (index, head) in written.iter().enumerate() {
            let number = i64::try_from(index.saturating_add(1)).map_err(|failed| format!("a number: {failed}"))?;
            if held(&lab, wall, number).await? != *head {
                return Err(format!("head {number} read after an overwrite and a delete marker is not the head written"));
            }
        }
        if latest(&lab.store, wall).await? != Anchored::Latest(nth(&written, 2)?) {
            return Err(String::from("the latest head after an overwrite and a delete marker is not head 3"));
        }
        // The written versions are all still there, each under its lock.
        let (after, _markers) = entries(&lab, wall).await?;
        for (_key, version) in &versions {
            if !after.iter().any(|(_listed, listed_version)| listed_version == version) {
                return Err(format!("version {version} is gone"));
            }
        }
        Ok(())
    })
}

#[test]
fn immutable_a_removed_tail_is_named_after_the_sealer_restarts() -> Result<(), String> {
    run(async {
        let wall = id::issue();
        let signer = sealer(wall);
        let mut lab = lab(signer.key()).await?;
        let blocks = history(wall, 5, 5, 0)?;
        match fine("five blocks", signer.seal_log(Chain::of(wall, stored(&blocks)), &mut lab.store).await)? {
            Outcome::Signed(5) => {}
            other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => return Err(format!("five blocks were not five heads: {other:?}")),
        }
        drop(signer);
        drop(lab.store);
        // The sealer restarts: its key from the same seed, its connection to the store new, no memory of what it signed.
        let restarted = sealer(wall);
        let mut store = S3Heads::connect(restarted.key(), lab.bucket.clone(), 1, &trust()?).await.map_err(|refusal| format!("a store: {refusal:?}"))?;
        let cut = blocks.get(..3).ok_or("three blocks")?;
        match fine("a cut log", restarted.seal_log(Chain::of(wall, stored(cut)), &mut store).await)? {
            Outcome::Withheld(report) if report.findings() == [Finding::<Infallible>::TailRemoved { from: 4, to: 5 }] => {}
            other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => return Err(format!("the cut log was not named as a removed tail: {other:?}")),
        }
        // The case a store in memory cannot hold: a store that was restarted with the sealer has no head, and signs the cut log.
        let mut forgotten = MemoryHeads::signed_by(restarted.key());
        match fine("a cut log, memory restarted", restarted.seal_log(Chain::of(wall, stored(cut)), &mut forgotten).await)? {
            Outcome::Signed(3) => {}
            other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => return Err(format!("the store in memory did not forget the tail: {other:?}")),
        }
        // The log as it was, still sealed, gives nothing new; two blocks more give two heads.
        match fine("the log as signed", restarted.seal_log(Chain::of(wall, stored(&blocks)), &mut store).await)? {
            Outcome::Signed(0) => Ok(()),
            other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => Err(format!("the untouched log was signed again: {other:?}")),
        }
    })
}

#[test]
fn deterministic_the_same_heads_in_two_stores_are_the_same_objects_and_a_head_twice_is_one_object() -> Result<(), String> {
    run(async {
        let wall = id::issue();
        let signer = sealer(wall);
        let (mut first, mut second) = (lab(signer.key()).await?, lab(signer.key()).await?);
        let written = heads(&signer, wall, 4, 0)?;
        for head in &written {
            put(&mut first, head.clone()).await?;
            put(&mut second, head.clone()).await?;
        }
        // Every head again, in both: nothing is added.
        for head in &written {
            put(&mut first, head.clone()).await?;
        }
        let ((keys_first, _), (keys_second, _)) = (entries(&first, wall).await?, entries(&second, wall).await?);
        let names = |listed: &[(String, String)]| listed.iter().map(|(key, _version)| key.clone()).collect::<Vec<String>>();
        if keys_first.len() != 4 || names(&keys_first) != names(&keys_second) {
            return Err(format!("the stores differ or a head twice made an object: {keys_first:?} against {keys_second:?}"));
        }
        for number in 1..=4_i64 {
            if held(&first, wall, number).await? != held(&second, wall, number).await? {
                return Err(format!("head {number} differs between two stores"));
            }
        }
        if latest(&first.store, wall).await? != latest(&second.store, wall).await? {
            return Err(String::from("the latest head differs between two stores"));
        }
        Ok(())
    })
}

#[test]
fn correct_every_refusal_has_its_code() -> Result<(), String> {
    run(async {
        let wall = id::issue();
        let signer = sealer(wall);
        let mut lab = lab(signer.key()).await?;
        let written = heads(&signer, wall, 3, 0)?;
        let other_history = heads(&signer, wall, 3, 77)?;
        let another = Sealer::for_wall(wall, [9_u8; 32]);
        want_coded("a head another key signed", lab.store.write_head(fine("a signed head", another.sign(nth(&written, 0)?.head()))?).await, Refusal::HeadSignatureRefused, "JG727")?;
        want_coded("head 2 before head 1", lab.store.write_head(nth(&written, 1)?).await, Refusal::PublishRefused, "JG717")?;
        put(&mut lab, nth(&written, 0)?).await?;
        put(&mut lab, nth(&written, 0)?).await?;
        want_coded("head 3 before head 2", lab.store.write_head(nth(&written, 2)?).await, Refusal::PublishRefused, "JG717")?;
        put(&mut lab, nth(&written, 1)?).await?;
        want_coded("another head for number 2", lab.store.write_head(nth(&other_history, 1)?).await, Refusal::PublishConflict, "JG718")?;
        want_coded("another head for number 1", lab.store.write_head(nth(&other_history, 0)?).await, Refusal::PublishConflict, "JG718")?;
        put(&mut lab, nth(&written, 2)?).await?;
        if latest(&lab.store, wall).await? != Anchored::Latest(nth(&written, 2)?) {
            return Err(String::from("the latest head is not number 3"));
        }
        if latest(&lab.store, id::issue()).await? != Anchored::Nothing {
            return Err(String::from("a wall with no head has a latest"));
        }
        if lab.store.at(wall, 4).await != Ok(Held::Absent) {
            return Err(String::from("number 4 is held"));
        }
        // A store nothing answers at, and a bucket that is not there.
        let mut nowhere = S3Heads::over(dead(), lab.bucket.clone(), Duration::from_secs(86_400), signer.key());
        want_coded("a write to nowhere", nowhere.write_head(nth(&written, 0)?).await, Refusal::PublishUnreachable, "JG719")?;
        want_coded("a read from nowhere", nowhere.latest(wall).await.map(|_anchored| ()), Refusal::PublishUnreachable, "JG719")?;
        let mut missing = S3Heads::over(raw().await?, format!("heads-{}", id::issue().simple()), Duration::from_secs(86_400), signer.key());
        match missing.write_head(nth(&written, 0)?).await {
            Err(found @ Refusal::PublishAnswered(_)) if matches!(&found, Refusal::PublishAnswered(answered) if answered.status() == 404) && found.code() == "JG733" => Ok(()),
            other => Err(format!("a write to a bucket not there: want PublishAnswered with status 404 (JG733), got {other:?}")),
        }
    })
}

#[test]
fn enforced_a_wrongly_signed_head_is_refused_and_nothing_is_written() -> Result<(), String> {
    run(async {
        let wall = id::issue();
        let signer = sealer(wall);
        let mut lab = lab(signer.key()).await?;
        let written = heads(&signer, wall, 1, 0)?;
        let genuine = nth(&written, 0)?;
        let another = Sealer::for_wall(wall, [9_u8; 32]);
        let mut flipped = genuine.signature();
        if let Some(byte) = flipped.first_mut() {
            *byte ^= 1;
        }
        want_coded("another key's signature", lab.store.write_head(fine("a signed head", another.sign(genuine.head()))?).await, Refusal::HeadSignatureRefused, "JG727")?;
        want_coded("one bit of the signature changed", lab.store.write_head(SignedHead::signed(genuine.head().clone(), flipped)).await, Refusal::HeadSignatureRefused, "JG727")?;
        want_coded("a signature of zeros", lab.store.write_head(SignedHead::signed(genuine.head().clone(), [0_u8; 64])).await, Refusal::HeadSignatureRefused, "JG727")?;
        let (listed, markers) = entries(&lab, wall).await?;
        if !listed.is_empty() || markers != 0 || latest(&lab.store, wall).await? != Anchored::Nothing {
            return Err(String::from("a wrongly signed head left something in the store"));
        }
        put(&mut lab, genuine).await
    })
}

#[test]
fn atomic_a_refused_write_leaves_the_store_as_it_was_and_a_write_is_one_whole_object() -> Result<(), String> {
    run(async {
        let wall = id::issue();
        let signer = sealer(wall);
        let mut lab = lab(signer.key()).await?;
        let written = heads(&signer, wall, 3, 0)?;
        let other_history = heads(&signer, wall, 3, 77)?;
        put(&mut lab, nth(&written, 0)?).await?;
        let before = entries(&lab, wall).await?;
        let another = Sealer::for_wall(wall, [9_u8; 32]);
        want_coded("a gap", lab.store.write_head(nth(&written, 2)?).await, Refusal::PublishRefused, "JG717")?;
        want_coded("a conflict", lab.store.write_head(nth(&other_history, 0)?).await, Refusal::PublishConflict, "JG718")?;
        want_coded("a wrong signature", lab.store.write_head(fine("a signed head", another.sign(nth(&written, 1)?.head()))?).await, Refusal::HeadSignatureRefused, "JG727")?;
        if entries(&lab, wall).await? != before {
            return Err(String::from("a refused write changed the store"));
        }
        // One write, one object, whole: its body is the head's 32 bytes and the signature's 64.
        let (listed, _markers) = entries(&lab, wall).await?;
        let (key, version) = listed.first().ok_or("an object")?;
        let object = lab.raw.get_object().bucket(&lab.bucket).key(key).version_id(version).send().await.map_err(|failed| format!("a read: {failed:?}"))?;
        let bytes = object.body.collect().await.map_err(|failed| format!("a body: {failed}"))?.into_bytes();
        if bytes.len() != 96 || bytes.get(..32) != Some(&nth(&written, 0)?.head().head()[..]) || bytes.get(32..) != Some(&nth(&written, 0)?.signature()[..]) {
            return Err(format!("the object is not the head and its signature: {} bytes", bytes.len()));
        }
        Ok(())
    })
}

#[test]
fn isolated_two_walls_never_read_each_others_heads() -> Result<(), String> {
    run(async {
        let (one, two) = (id::issue(), id::issue());
        let mut lab = lab(sealer(one).key()).await?;
        let (of_one, of_two) = (heads(&sealer(one), one, 3, 0)?, heads(&sealer(two), two, 2, 0)?);
        // Interleaved: each wall's number 1 is its own, no conflict with the other's.
        put(&mut lab, nth(&of_one, 0)?).await?;
        put(&mut lab, nth(&of_two, 0)?).await?;
        put(&mut lab, nth(&of_one, 1)?).await?;
        put(&mut lab, nth(&of_two, 1)?).await?;
        put(&mut lab, nth(&of_one, 2)?).await?;
        if latest(&lab.store, one).await? != Anchored::Latest(nth(&of_one, 2)?) || latest(&lab.store, two).await? != Anchored::Latest(nth(&of_two, 1)?) {
            return Err(String::from("a wall's latest head is not its own"));
        }
        if held(&lab, one, 2).await? == held(&lab, two, 2).await? {
            return Err(String::from("two walls hold the same head at number 2"));
        }
        if lab.store.at(two, 3).await != Ok(Held::Absent) {
            return Err(String::from("the second wall holds a number only the first has"));
        }
        if latest(&lab.store, id::issue()).await? != Anchored::Nothing {
            return Err(String::from("a third wall reads a head"));
        }
        let ((first, _), (second, _)) = (entries(&lab, one).await?, entries(&lab, two).await?);
        if first.len() != 3 || second.len() != 2 {
            return Err(String::from("a wall's objects are not its own"));
        }
        Ok(())
    })
}

#[test]
fn concurrent_two_writers_racing_for_a_number_one_wins_twenty_rounds() -> Result<(), String> {
    run(async {
        // The key only: this sealer never signs, so any wall does.
        let lab = lab(sealer(Uuid::nil()).key()).await?;
        for round in 1..=20_i64 {
            let wall = id::issue();
            let (mine, other) = (heads(&sealer(wall), wall, 2, 0)?, heads(&sealer(wall), wall, 2, round)?);
            // Number 1 is first written one way; the race is for number 2, each writer with its own head, the second one's history forked.
            let mut seeded = lab.store.clone();
            fine("head 1", seeded.write_head(nth(&mine, 0)?).await)?;
            let (a, b) = (nth(&mine, 1)?, nth(&other, 1)?);
            let (mut left, mut right) = (lab.store.clone(), lab.store.clone());
            let (sent_a, sent_b) = (a.clone(), b.clone());
            let one = tokio::spawn(async move { left.write_head(sent_a).await });
            let two = tokio::spawn(async move { right.write_head(sent_b).await });
            let (first, second) = (one.await.map_err(|failed| format!("a writer: {failed}"))?, two.await.map_err(|failed| format!("a writer: {failed}"))?);
            let winner = match (first, second) {
                (Ok(()), Err(Refusal::PublishConflict)) => a,
                (Err(Refusal::PublishConflict), Ok(())) => b,
                other => return Err(format!("round {round}: want one win and one conflict, got {other:?}")),
            };
            if held(&lab, wall, 2).await? != winner || latest(&lab.store, wall).await? != Anchored::Latest(winner) {
                return Err(format!("round {round}: the store does not hold the winner's head"));
            }
        }
        Ok(())
    })
}

#[test]
fn audited_each_head_names_its_wall_its_number_and_its_signature() -> Result<(), String> {
    run(async {
        let wall = id::issue();
        let signer = sealer(wall);
        let mut lab = lab(signer.key()).await?;
        let written = heads(&signer, wall, 3, 0)?;
        for head in &written {
            put(&mut lab, head.clone()).await?;
        }
        for number in 1..=3_i64 {
            let read = held(&lab, wall, number).await?;
            let expected = nth(&written, usize::try_from(number.saturating_sub(1)).map_err(|failed| format!("an index: {failed}"))?)?;
            if read.head().wall() != wall || read.head().sequence() != number || read.signature() != expected.signature() {
                return Err(format!("head {number} does not name its wall, number and signature"));
            }
            let published = fine("its signature", read.published(&signer.key()))?;
            if (published.wall(), published.sequence()) != (wall, number) {
                return Err(format!("head {number}'s signature is not over its wall and number"));
            }
        }
        // The object's own key names the wall and (reversed) the number.
        let (listed, _markers) = entries(&lab, wall).await?;
        let wall_text = wall.hyphenated().to_string();
        if !listed.iter().all(|(key, _version)| key.starts_with("heads/") && key.contains(&wall_text)) {
            return Err(format!("an object's key does not name the wall: {listed:?}"));
        }
        Ok(())
    })
}

fn percentile(sorted: &[Duration], percent: usize) -> Result<Duration, String> {
    let at = sorted.len().saturating_mul(percent).saturating_div(100).min(sorted.len().saturating_sub(1));
    sorted.get(at).copied().ok_or_else(|| String::from("no sample"))
}

fn report(what: &str, mut samples: Vec<Duration>, total: Duration) -> Result<(), String> {
    samples.sort();
    let micros = total.as_micros();
    let count = u128::try_from(samples.len()).map_err(|failed| format!("a count: {failed}"))?;
    let per_second = count.saturating_mul(1_000_000).checked_div(micros).ok_or("no time passed")?;
    println!("load {what}: {count} in {} ms, {per_second} per second, p50 {} us, p99 {} us", total.as_millis(), percentile(&samples, 50)?.as_micros(), percentile(&samples, 99)?.as_micros());
    Ok(())
}

#[test]
fn load_heads_written_and_read_per_second_with_p50_and_p99() -> Result<(), String> {
    run(async {
        let wall = id::issue();
        let signer = sealer(wall);
        let mut lab = lab(signer.key()).await?;
        let count = 200_i64;
        let written = heads(&signer, wall, count, 0)?;
        let (mut writes, started) = (Vec::new(), Instant::now());
        for head in &written {
            let one = Instant::now();
            put(&mut lab, head.clone()).await?;
            writes.push(one.elapsed());
        }
        report("writes, one writer, one wall", writes, started.elapsed())?;
        let (mut reads, started) = (Vec::new(), Instant::now());
        for number in 1..=count {
            let one = Instant::now();
            let _head = held(&lab, wall, number).await?;
            reads.push(one.elapsed());
        }
        report("reads of a given number", reads, started.elapsed())?;
        let (mut latests, started) = (Vec::new(), Instant::now());
        for _round in 0..count {
            let one = Instant::now();
            let _head = latest(&lab.store, wall).await?;
            latests.push(one.elapsed());
        }
        report("reads of the latest", latests, started.elapsed())?;
        // Eight writers, each its own wall.
        let started = Instant::now();
        let mut writers = Vec::new();
        for _writer in 0..8 {
            let own_wall = id::issue();
            let (mut store, own) = (lab.store.clone(), heads(&sealer(own_wall), own_wall, 25, 0)?);
            writers.push(tokio::spawn(async move {
                let mut samples = Vec::new();
                for head in own {
                    let one = Instant::now();
                    store.write_head(head).await?;
                    samples.push(one.elapsed());
                }
                Ok::<Vec<Duration>, Refusal>(samples)
            }));
        }
        let mut all = Vec::new();
        for writer in writers {
            all.extend(fine("a writer", writer.await.map_err(|failed| format!("a writer: {failed}"))?)?);
        }
        report("writes, eight writers, a wall each", all, started.elapsed())
    })
}
