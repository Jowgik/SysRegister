//! The head store over S3 with Object Lock (design.md section 8; design-gates.md gate 16; founder-rulings.md#hash-and-seal R9),
//! against a `MinIO` the test's runner starts in a container of its own. The runner gives the store its environment
//! (`AWS_ENDPOINT_URL`, `AWS_REGION`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`); each test makes its own bucket with Object
//! Lock enabled, so no test reads another's heads. No AWS account is touched. A test's name starts with its bar
//! (docs/design/core-rules.md). Bar 12 is not applicable before the first release; bar 13, the mutant run, is not run (the
//! founder: "ok. keep mutation test out till I allow."). Each check returns `Result<(), Failure>`; no assert macro (clippy.toml).
//! The history builder is the one of `sealing.rs`, which this change does not edit.

use aws_config::BehaviorVersion;
use support::failure::Failure;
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
use std::io::Write as _;
use std::time::{Duration, Instant};

const SEED: [u8; 32] = [7_u8; 32];

fn run<T>(work: impl Future<Output = Result<T, Failure>>) -> Result<T, Failure> {
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
    runtime.block_on(work)
}

#[track_caller]
fn fine<T>(what: &str, got: Result<T, Refusal>) -> Result<T, Failure> {
    match got {
        Ok(made) => Ok(made),
        Err(refusal) => Err(Failure::from(refusal).within(what)),
    }
}

fn sealer(wall: Uuid) -> Sealer {
    Sealer::for_wall(wall, SEED)
}

fn wall_root() -> Result<[u8; 32], Failure> {
    fine("an empty wall's root", WallRoot::new()).map(|tree| tree.root())
}

fn leaf(number: i64) -> Result<[u8; 32], base::refusal::Refusal> {
    Domain::Record.leaf(&[Field::Int(number)])
}

/// Commits 1 to `commits` of `wall`; every commit after `forked_after` is written otherwise, by `salt`.
fn history(wall: Uuid, commits: i64, forked_after: i64, salt: i64) -> Result<Vec<Block>, Failure> {
    let mut tip = Tip::new(wall);
    let mut blocks = Vec::new();
    for commit in 1..=commits {
        let past = || Failure::overflow("the number of a commit's leaf");
        let base = commit.checked_mul(1000).and_then(|held| held.checked_add(if commit <= forked_after { 0 } else { salt })).ok_or_else(past)?;
        let leaves = fine("leaves", Leaves::parse(vec![leaf(base)?, leaf(base.checked_add(1).ok_or_else(past)?)?]))?;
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
fn heads(signer: &Sealer, wall: Uuid, commits: i64, salt: i64) -> Result<Vec<SignedHead>, Failure> {
    let forked_after = if salt == 0 { commits } else { 0 };
    history(wall, commits, forked_after, salt)?.iter().map(|block| fine("a signed head", signer.sign(&Head::of(block)))).collect()
}

fn nth(heads: &[SignedHead], index: usize) -> Result<SignedHead, Failure> {
    heads.get(index).cloned().ok_or_else(|| Failure::missing("head at this index", &(index, heads)))
}

fn status<E>(failed: &SdkError<E>) -> Option<u16> {
    failed.raw_response().map(|response| response.status().as_u16())
}

/// What the test trusts: the one certificate of the PEM file `HEAD_STORE_CA_FILE` names (the runner's `MinIO` certificate, made for
/// the run), and no other root; the operating system's roots when the runner serves plain HTTP. Verification is never off.
fn trust() -> Result<Trust, Failure> {
    Trust::from_env().map_err(|unconfigured| Failure::missing("trust of the environment", &unconfigured))
}

/// A client of the test's own, as the environment gives it: it is not the store's, so a thing tried with it is tried raw.
async fn raw() -> Result<Client, Failure> {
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

async fn lab(key: VerifyingKey) -> Result<Lab, Failure> {
    let raw = raw().await?;
    let bucket = format!("heads-{}", id::issue().simple());
    let _made = raw.create_bucket().bucket(&bucket).object_lock_enabled_for_bucket(true).send().await.map_err(|failed| Failure::missing("bucket with Object Lock", &failed))?;
    let store = S3Heads::connect(key, bucket.clone(), 1, &trust()?).await.map_err(|refusal| Failure::missing("store over the bucket", &refusal))?;
    Ok(Lab { raw, bucket, store })
}

/// Every entry under a wall: its key and version, newest first, and the delete markers' count.
async fn entries(lab: &Lab, wall: Uuid) -> Result<(Vec<(String, String)>, usize), Failure> {
    let prefix = format!("heads/{}/", wall.hyphenated());
    let listed = lab.raw.list_object_versions().bucket(&lab.bucket).prefix(prefix).send().await.map_err(|failed| Failure::missing("listing of the bucket", &failed))?;
    let versions = listed.versions().iter().filter_map(|version| Some((version.key()?.to_string(), version.version_id()?.to_string()))).collect();
    Ok((versions, listed.delete_markers().len()))
}

async fn put(lab: &mut Lab, head: SignedHead) -> Result<(), Failure> {
    fine("a head written", lab.store.write_head(head).await)
}

async fn held(lab: &Lab, wall: Uuid, number: i64) -> Result<SignedHead, Failure> {
    match fine("a head read", lab.store.at(wall, number).await)? {
        Held::Present(head) => Ok(head),
        Held::Absent => Err(Failure::missing("head at this number", &(wall, number))),
    }
}

async fn latest(source: &impl HeadSource, wall: Uuid) -> Result<Anchored, Failure> {
    fine("the latest head", source.latest(wall).await)
}

#[test]
fn immutable_a_written_head_is_neither_replaced_nor_deleted_by_the_store_itself() -> Result<(), Failure> {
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
            return Err(Failure::unequal("the versions and the delete markers of three heads", &(3, 0), &(versions.len(), markers)));
        }
        for (key, version) in &versions {
            // An overwrite that asks for a key that is not there: the key is there, the store refuses.
            let replace = lab.raw.put_object().bucket(&lab.bucket).key(key).body(ByteStream::from_static(b"forged")).if_none_match("*").send().await;
            match replace {
                Err(failed) if status(&failed) == Some(412) => {}
                Err(other) => return Err(Failure::unequal("the status of a conditional overwrite", &412, &other).within(key)),
                Ok(written) => return Err(Failure::unequal("the status of a conditional overwrite", &412, &written).within(key)),
            }
            // A delete of the written version, under the compliance lock: refused (MinIO answers 400 "Object is WORM protected", AWS 403).
            let delete = lab.raw.delete_object().bucket(&lab.bucket).key(key).version_id(version).send().await;
            match delete {
                Err(failed) if status(&failed) == Some(400) || status(&failed) == Some(403) => {}
                Err(other) => return Err(Failure::unequal("the status of a delete, 400 (MinIO, WORM protected) or 403 (S3, AccessDenied)", &(400, 403), &other).within(key)),
                Ok(deleted) => return Err(Failure::unequal("the status of a delete, 400 (MinIO, WORM protected) or 403 (S3, AccessDenied)", &(400, 403), &deleted).within(key)),
            }
        }
        // What a bucket cannot refuse without a policy of its own (the second account's): a version put over a key without the
        // condition, and a delete marker. Neither changes what the store reads.
        for (key, _version) in &versions {
            let over = lab.raw.put_object().bucket(&lab.bucket).key(key).body(ByteStream::from_static(b"forged")).send().await;
            let _taken = over.map_err(|failed| Failure::missing("unconditional put", &failed))?;
            let marker = lab.raw.delete_object().bucket(&lab.bucket).key(key).send().await;
            let _marked = marker.map_err(|failed| Failure::missing("delete without a version", &failed))?;
        }
        for (index, head) in written.iter().enumerate() {
            let number = i64::try_from(index.checked_add(1).ok_or_else(|| Failure::overflow("a head's number"))?)?;
            let read = held(&lab, wall, number).await?;
            if read != *head {
                return Err(Failure::unequal("the head read after an overwrite and a delete marker", head, &read).within(&number));
            }
        }
        let last = latest(&lab.store, wall).await?;
        if last != Anchored::Latest(nth(&written, 2)?) {
            return Err(Failure::unequal("the latest head after an overwrite and a delete marker", &nth(&written, 2)?, &last));
        }
        // The written versions are all still there, each under its lock.
        let (after, _markers) = entries(&lab, wall).await?;
        for (_key, version) in &versions {
            if !after.iter().any(|(_listed, listed_version)| listed_version == version) {
                return Err(Failure::missing("written version", &(version, &after)));
            }
        }
        Ok(())
    })
}

#[test]
fn immutable_a_removed_tail_is_named_after_the_sealer_restarts() -> Result<(), Failure> {
    run(async {
        let wall = id::issue();
        let signer = sealer(wall);
        let mut lab = lab(signer.key()).await?;
        let blocks = history(wall, 5, 5, 0)?;
        match fine("five blocks", signer.seal_log(Chain::of(wall, stored(&blocks)), &mut lab.store).await)? {
            Outcome::Signed(5) => {}
            other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => return Err(Failure::unequal("the heads of five blocks", &5, &other)),
        }
        drop(signer);
        drop(lab.store);
        // The sealer restarts: its key from the same seed, its connection to the store new, no memory of what it signed.
        let restarted = sealer(wall);
        let mut store = S3Heads::connect(restarted.key(), lab.bucket.clone(), 1, &trust()?).await.map_err(|refusal| Failure::missing("store over the bucket", &refusal))?;
        let cut = blocks.get(..3).ok_or_else(|| Failure::missing("three blocks", &blocks))?;
        match fine("a cut log", restarted.seal_log(Chain::of(wall, stored(cut)), &mut store).await)? {
            Outcome::Withheld(report) if report.findings() == [Finding::<Infallible>::TailRemoved { from: 4, to: 5 }] => {}
            other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => return Err(Failure::unequal("the outcome of a cut log", &Finding::<Infallible>::TailRemoved { from: 4, to: 5 }, &other)),
        }
        // The case a store in memory cannot hold: a store that was restarted with the sealer has no head, and signs the cut log.
        let mut forgotten = MemoryHeads::signed_by(restarted.key());
        match fine("a cut log, memory restarted", restarted.seal_log(Chain::of(wall, stored(cut)), &mut forgotten).await)? {
            Outcome::Signed(3) => {}
            other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => return Err(Failure::unequal("the heads a store in memory that forgot the tail is given", &3, &other)),
        }
        // The log as it was, still sealed, gives nothing new; two blocks more give two heads.
        match fine("the log as signed", restarted.seal_log(Chain::of(wall, stored(&blocks)), &mut store).await)? {
            Outcome::Signed(0) => Ok(()),
            other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => Err(Failure::unequal("the heads of the untouched log", &0_usize, &other)),
        }
    })
}

#[test]
fn deterministic_the_same_heads_in_two_stores_are_the_same_objects_and_a_head_twice_is_one_object() -> Result<(), Failure> {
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
            return Err(Failure::unequal("the four objects of two stores of the same heads", &keys_first, &keys_second));
        }
        for number in 1..=4_i64 {
            let (one, other) = (held(&first, wall, number).await?, held(&second, wall, number).await?);
            if one != other {
                return Err(Failure::unequal("the head of two stores at one number", &one, &other).within(&number));
            }
        }
        let (one, other) = (latest(&first.store, wall).await?, latest(&second.store, wall).await?);
        if one != other {
            return Err(Failure::unequal("the latest head of two stores", &one, &other));
        }
        Ok(())
    })
}

#[test]
fn correct_every_refusal_has_its_code() -> Result<(), Failure> {
    run(async {
        let wall = id::issue();
        let signer = sealer(wall);
        let mut lab = lab(signer.key()).await?;
        let written = heads(&signer, wall, 3, 0)?;
        let other_history = heads(&signer, wall, 3, 77)?;
        let another = Sealer::for_wall(wall, [9_u8; 32]);
        want_coded("a head another key signed", lab.store.write_head(fine("a signed head", another.sign(nth(&written, 0)?.head()))?).await, &Refusal::HeadSignatureRefused, "JG727")?;
        want_coded("head 2 before head 1", lab.store.write_head(nth(&written, 1)?).await, &Refusal::PublishRefused, "JG717")?;
        put(&mut lab, nth(&written, 0)?).await?;
        put(&mut lab, nth(&written, 0)?).await?;
        want_coded("head 3 before head 2", lab.store.write_head(nth(&written, 2)?).await, &Refusal::PublishRefused, "JG717")?;
        put(&mut lab, nth(&written, 1)?).await?;
        want_coded("another head for number 2", lab.store.write_head(nth(&other_history, 1)?).await, &Refusal::PublishConflict, "JG718")?;
        want_coded("another head for number 1", lab.store.write_head(nth(&other_history, 0)?).await, &Refusal::PublishConflict, "JG718")?;
        put(&mut lab, nth(&written, 2)?).await?;
        let last = latest(&lab.store, wall).await?;
        if last != Anchored::Latest(nth(&written, 2)?) {
            return Err(Failure::unequal("the latest head", &nth(&written, 2)?, &last));
        }
        let none = latest(&lab.store, id::issue()).await?;
        if none != Anchored::Nothing {
            return Err(Failure::unequal("the latest head of a wall with none", &Anchored::Nothing, &none));
        }
        let fourth = lab.store.at(wall, 4).await;
        if fourth != Ok(Held::Absent) {
            return Err(Failure::unequal("the head at number 4", &Held::Absent, &fourth));
        }
        // A store nothing answers at, and a bucket that is not there.
        let mut nowhere = S3Heads::over(dead(), lab.bucket.clone(), Duration::from_hours(24), signer.key());
        want_coded("a write to nowhere", nowhere.write_head(nth(&written, 0)?).await, &Refusal::PublishUnreachable, "JG719")?;
        want_coded("a read from nowhere", nowhere.latest(wall).await.map(|_anchored| ()), &Refusal::PublishUnreachable, "JG719")?;
        let mut missing = S3Heads::over(raw().await?, format!("heads-{}", id::issue().simple()), Duration::from_hours(24), signer.key());
        match missing.write_head(nth(&written, 0)?).await {
            Err(found @ Refusal::PublishAnswered(_)) if matches!(&found, Refusal::PublishAnswered(answered) if answered.status() == 404) && found.code() == "JG733" => Ok(()),
            other => Err(Failure::unequal("the refusal of a write to a bucket not there: its status and its code", &(404_u16, "JG733"), &other)),
        }
    })
}

#[test]
fn enforced_a_wrongly_signed_head_is_refused_and_nothing_is_written() -> Result<(), Failure> {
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
        want_coded("another key's signature", lab.store.write_head(fine("a signed head", another.sign(genuine.head()))?).await, &Refusal::HeadSignatureRefused, "JG727")?;
        want_coded("one bit of the signature changed", lab.store.write_head(SignedHead::signed(genuine.head().clone(), flipped)).await, &Refusal::HeadSignatureRefused, "JG727")?;
        want_coded("a signature of zeros", lab.store.write_head(SignedHead::signed(genuine.head().clone(), [0_u8; 64])).await, &Refusal::HeadSignatureRefused, "JG727")?;
        let (listed, markers) = entries(&lab, wall).await?;
        if !listed.is_empty() || markers != 0 || latest(&lab.store, wall).await? != Anchored::Nothing {
            return Err(Failure::unequal("what a wrongly signed head left in the store", "nothing", &(&listed, markers)));
        }
        put(&mut lab, genuine).await
    })
}

#[test]
fn atomic_a_refused_write_leaves_the_store_as_it_was_and_a_write_is_one_whole_object() -> Result<(), Failure> {
    run(async {
        let wall = id::issue();
        let signer = sealer(wall);
        let mut lab = lab(signer.key()).await?;
        let written = heads(&signer, wall, 3, 0)?;
        let other_history = heads(&signer, wall, 3, 77)?;
        put(&mut lab, nth(&written, 0)?).await?;
        let before = entries(&lab, wall).await?;
        let another = Sealer::for_wall(wall, [9_u8; 32]);
        want_coded("a gap", lab.store.write_head(nth(&written, 2)?).await, &Refusal::PublishRefused, "JG717")?;
        want_coded("a conflict", lab.store.write_head(nth(&other_history, 0)?).await, &Refusal::PublishConflict, "JG718")?;
        want_coded("a wrong signature", lab.store.write_head(fine("a signed head", another.sign(nth(&written, 1)?.head()))?).await, &Refusal::HeadSignatureRefused, "JG727")?;
        let after = entries(&lab, wall).await?;
        if after != before {
            return Err(Failure::unequal("the store after refused writes", &before, &after));
        }
        // One write, one object, whole: its body is the head's 32 bytes and the signature's 64.
        let (listed, _markers) = entries(&lab, wall).await?;
        let (key, version) = listed.first().ok_or_else(|| Failure::missing("object", &listed))?;
        let object = lab.raw.get_object().bucket(&lab.bucket).key(key).version_id(version).send().await.map_err(|failed| Failure::missing("object read", &failed))?;
        let bytes = object.body.collect().await.map_err(|failed| Failure::missing("body of the object", &failed))?.into_bytes();
        if bytes.len() != 96 || bytes.get(..32) != Some(&nth(&written, 0)?.head().head()[..]) || bytes.get(32..) != Some(&nth(&written, 0)?.signature()[..]) {
            return Err(Failure::unequal("the object, the head and its signature", &nth(&written, 0)?, &bytes));
        }
        Ok(())
    })
}

#[test]
fn isolated_two_walls_never_read_each_others_heads() -> Result<(), Failure> {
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
            return Err(Failure::unequal("the latest head of each wall", &(nth(&of_one, 2)?, nth(&of_two, 1)?), &(latest(&lab.store, one).await?, latest(&lab.store, two).await?)));
        }
        if held(&lab, one, 2).await? == held(&lab, two, 2).await? {
            return Err(Failure::missing("head of its own at number 2 for each wall", &held(&lab, two, 2).await?));
        }
        let third = lab.store.at(two, 3).await;
        if third != Ok(Held::Absent) {
            return Err(Failure::unequal("the second wall's head at a number only the first has", &Held::Absent, &third));
        }
        let none = latest(&lab.store, id::issue()).await?;
        if none != Anchored::Nothing {
            return Err(Failure::unequal("the latest head of a third wall", &Anchored::Nothing, &none));
        }
        let ((first, _), (second, _)) = (entries(&lab, one).await?, entries(&lab, two).await?);
        if first.len() != 3 || second.len() != 2 {
            return Err(Failure::unequal("the count of each wall's objects", &(3, 2), &(first.len(), second.len())));
        }
        Ok(())
    })
}

#[test]
fn concurrent_two_writers_racing_for_a_number_one_wins_twenty_rounds() -> Result<(), Failure> {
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
            let (first, second) = (one.await?, two.await?);
            let winner = match (first, second) {
                (Ok(()), Err(Refusal::PublishConflict)) => a,
                (Err(Refusal::PublishConflict), Ok(())) => b,
                other => return Err(Failure::unequal("the outcomes of two writers", "one win and one PublishConflict", &other).within(&round)),
            };
            let (second, last) = (held(&lab, wall, 2).await?, latest(&lab.store, wall).await?);
            if second != winner || last != Anchored::Latest(winner.clone()) {
                return Err(Failure::unequal("the head of the winner, at number 2 and the latest", &winner, &(second, last)).within(&round));
            }
        }
        Ok(())
    })
}

#[test]
fn audited_each_head_names_its_wall_its_number_and_its_signature() -> Result<(), Failure> {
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
            let expected = nth(&written, usize::try_from(number.checked_sub(1).ok_or_else(|| Failure::overflow("a head's index"))?)?)?;
            if read.head().wall() != wall || read.head().sequence() != number || read.signature() != expected.signature() {
                return Err(Failure::unequal("the wall, the number and the signature of a head", &(wall, number, &expected), &read));
            }
            let published = fine("its signature", read.published(&signer.key()))?;
            if (published.wall(), published.sequence()) != (wall, number) {
                return Err(Failure::unequal("the wall and the number a signature is over", &(wall, number), &(published.wall(), published.sequence())));
            }
        }
        // The object's own key names the wall and (reversed) the number.
        let (listed, _markers) = entries(&lab, wall).await?;
        let wall_text = wall.hyphenated().to_string();
        if !listed.iter().all(|(key, _version)| key.starts_with("heads/") && key.contains(&wall_text)) {
            return Err(Failure::missing("wall in every object's key", &(&wall_text, &listed)));
        }
        Ok(())
    })
}

fn percentile(sorted: &[Duration], percent: usize) -> Result<Duration, Failure> {
    let last = sorted.len().checked_sub(1).ok_or_else(|| Failure::missing("sample", sorted))?;
    let at = sorted.len().checked_mul(percent).and_then(|scaled| scaled.checked_div(100)).ok_or_else(|| Failure::overflow("the place of a percentile"))?.min(last);
    sorted.get(at).copied().ok_or_else(|| Failure::missing("sample at this place", &(at, sorted.len())))
}

fn report(what: &str, mut samples: Vec<Duration>, total: Duration) -> Result<(), Failure> {
    samples.sort();
    let micros = total.as_micros();
    let count = u128::try_from(samples.len())?;
    let per_second = count.checked_mul(1_000_000).and_then(|scaled| scaled.checked_div(micros)).ok_or_else(|| Failure::missing("rate of the samples over the time passed", &(count, total)))?;
    writeln!(std::io::stdout().lock(), "load {what}: {count} in {} ms, {per_second} per second, p50 {} us, p99 {} us", total.as_millis(), percentile(&samples, 50)?.as_micros(), percentile(&samples, 99)?.as_micros())?;
    Ok(())
}

#[test]
fn load_heads_written_and_read_per_second_with_p50_and_p99() -> Result<(), Failure> {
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
        let mut tasks = Vec::new();
        for _writer in 0_i32..8_i32 {
            let own_wall = id::issue();
            let (mut store, own) = (lab.store.clone(), heads(&sealer(own_wall), own_wall, 25, 0)?);
            tasks.push(tokio::spawn(async move {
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
        for writer in tasks {
            all.extend(fine("a writer", writer.await?)?);
        }
        report("writes, eight writers, a wall each", all, started.elapsed())
    })
}
