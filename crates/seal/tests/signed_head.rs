//! The seal against the signed head (design.md E5 and section 11, "Store rolled back | Detected against the anchored head";
//! design-gates.md gate 1, "The seal's head is held where the engine cannot write, and the verifier checks against that head",
//! and gate 3, "A removed tail is detectable"). The sealer's key signs each head; the verifier compares a chain with the head
//! it signed last. Bars: correct (a head the sealer signed is published, each other head refused beside it), immutable and
//! audited (a changed, removed or added row, a changed or removed block and a removed tail are each named, each beside the
//! clean chain). Each check returns `Result<(), Failure>`; no assert macro (clippy.toml).

use base::id::{self, Uuid};
use support::failure::Failure;
use support::row::{good as fine, want};
use base::leaf::{Domain, Field};
use seal::block::{Block, Stored};
use seal::head::{Anchored, Head, HeadSource, SignedHead, sealer_key};
use seal::leaves::Leaves;
use seal::publish::Publication;
use seal::refusal::Refusal;
use seal::table::Table;
use seal::tip::Tip;
use seal::wall_root::WallRoot;
use seal::verify::Chain;

use seal::written::Written;
use sealer::signing::{Outcome, Sealer};
use sealer::store::MemoryHeads;
use seal::verify::Finding;
use seal::verify::Observed;

/// The answer of a store in memory: its future is ready when polled once, so no runtime is needed. A future that is not
/// ready fails the test by name.
fn now<T>(future: impl Future<Output = T>) -> Result<T, Failure> {
    match Future::poll(std::pin::pin!(future), &mut std::task::Context::from_waker(std::task::Waker::noop())) {
        std::task::Poll::Ready(done) => Ok(done),
        std::task::Poll::Pending => Err(Failure::unequal("the store in memory, asked once", "an answer", "none yet")),
    }
}

/// The root of a wall with no unit: the wall's root a block holds where the test says nothing of a wall.
fn wall_root() -> Result<[u8; 32], Failure> {
    fine("an empty wall's root", WallRoot::new()).map(|tree| tree.root())
}

fn leaf(number: i64) -> Result<[u8; 32], Failure> {
    Ok(Domain::Record.leaf(&[Field::Int(number)])?)
}

/// What commit `commit` wrote: two leaves in the transactions table.
fn written(commit: i64, salt: i64) -> Result<Written, Failure> {
    let past = || Failure::overflow("the number of a commit's leaf");
    let base = commit.checked_mul(1000).and_then(|held| held.checked_add(salt)).ok_or_else(past)?;
    let leaves = fine("leaves", Leaves::parse(vec![leaf(base)?, leaf(base.checked_add(1).ok_or_else(past)?)?]))?;
    Ok(Written::of(Table::Transactions, leaves))
}

/// The blocks of commits 1 to `commits` of `wall`, and the rows each commit recomputes to.
fn chain(wall: Uuid, commits: i64) -> Result<(Vec<Block>, Vec<Observed<std::convert::Infallible>>), Failure> {
    history(wall, commits, commits, 0)
}

/// The same, with every commit after `forked_after` written otherwise (by `salt`) and chained from the commit before it: a
/// history that holds together and is not the one the sealer signed.
fn history(wall: Uuid, commits: i64, forked_after: i64, salt: i64) -> Result<(Vec<Block>, Vec<Observed<std::convert::Infallible>>), Failure> {
    let mut tip = Tip::new(wall);
    let mut blocks = Vec::new();
    let mut observed = Vec::new();
    for commit in 1..=commits {
        let rows = written(commit, if commit <= forked_after { 0 } else { salt })?;
        let (block, next) = fine("a block", tip.seal(&rows, wall_root()?))?;
        tip = next;
        observed.push(fine("rows", Observed::<std::convert::Infallible>::of(commit, rows))?);
        blocks.push(block);
    }
    Ok((blocks, observed))
}

fn stored(blocks: &[Block]) -> Vec<Stored> {
    blocks.iter().cloned().map(Block::stored).collect()
}

fn sealer(wall: Uuid) -> Sealer {
    Sealer::for_wall(wall, [7_u8; 32])
}

fn block_of(blocks: &[Block], number: usize) -> Result<&Block, Failure> {
    number.checked_sub(1).and_then(|place| blocks.get(place)).ok_or_else(|| Failure::missing("such block", &blocks).within(&number))
}

/// A head store the sealer signed every block of `blocks` into.
fn signed_into(blocks: &[Block], wall: Uuid) -> Result<(MemoryHeads, ed25519_dalek::VerifyingKey), Failure> {
    let sealer = sealer(wall);
    let mut heads = MemoryHeads::signed_by(sealer.key());
    match fine("sealing", now(sealer.seal_log(Chain::of(wall, stored(blocks)), &mut heads))?)? {
        Outcome::Signed(_) => Ok((heads, sealer.key())),
        Outcome::Withheld(report) => Err(Failure::unequal("an intact chain", "signed", report.findings())),
    }
}

fn exactly(what: &str, findings: &[Finding<std::convert::Infallible>], mut expected: Vec<Finding<std::convert::Infallible>>) -> Result<(), Failure> {
    let mut found = findings.to_vec();
    found.sort();
    expected.sort();
    if found == expected { Ok(()) } else { Err(Failure::unequal("the findings, exactly", &expected, &found).within(what)) }
}

#[test]
fn correct_a_head_the_sealer_signed_is_published_and_every_other_is_refused() -> Result<(), Failure> {
    let wall = id::issue();
    let (blocks, _rows) = chain(wall, 3)?;
    let block = block_of(&blocks, 3)?;
    let key = sealer(wall).key();
    let signed = fine("a signed head", sealer(wall).sign(&Head::of(block)))?;
    let published = fine("the sealer's own head", signed.published(&key))?;
    if (published.wall(), published.sequence(), published.head()) != (block.wall(), block.sequence(), block.head()) {
        return Err(Failure::unequal("the published head", block, &published));
    }
    let other = Sealer::for_wall(wall, [9_u8; 32]).key();
    want("a key that is not the sealer's", signed.published(&other), &Refusal::HeadSignatureRefused)?;
    want("a head signed by another key", fine("a signed head", sealer_of_another(wall).sign(&Head::of(block)))?.published(&key), &Refusal::HeadSignatureRefused)?;
    let raw = signed.signature();
    let head = block.head();
    let (number, other_wall) = (block.sequence(), id::issue());
    want("the number changed", fine("a head", SignedHead::parse(wall, 2, &head, &raw))?.published(&key), &Refusal::HeadSignatureRefused)?;
    want("the wall changed", fine("a head", SignedHead::parse(other_wall, number, &head, &raw))?.published(&key), &Refusal::HeadSignatureRefused)?;
    want("the head changed", fine("a head", SignedHead::parse(wall, number, &[1_u8; 32], &raw))?.published(&key), &Refusal::HeadSignatureRefused)?;
    let mut flipped = raw;
    flipped.rotate_left(1);
    want("the signature changed", fine("a head", SignedHead::parse(wall, number, &head, &flipped))?.published(&key), &Refusal::HeadSignatureRefused)?;
    let parsed = fine("the signed head parsed from raw values", SignedHead::parse(wall, number, &head, &raw))?;
    fine("raw values of a good head", parsed.published(&key)).map(|_published| ())
}

fn sealer_of_another(wall: Uuid) -> Sealer {
    Sealer::for_wall(wall, [9_u8; 32])
}

#[test]
fn correct_what_a_head_store_gives_back_is_parsed_and_a_head_not_signed_is_never_read_as_none() -> Result<(), Failure> {
    let wall = id::issue();
    let (blocks, _rows) = chain(wall, 2)?;
    let signed = fine("a signed head", sealer(wall).sign(&Head::of(block_of(&blocks, 2)?)))?;
    let raw = signed.signature();
    want("a signature of 63 bytes", SignedHead::parse(wall, 2, &block_of(&blocks, 2)?.head(), raw.get(1..).ok_or_else(|| Failure::missing("last 63 bytes", &raw))?), &Refusal::SignatureNotSixtyFourBytes)?;
    want("a head of 31 bytes", SignedHead::parse(wall, 2, &[0_u8; 31], &raw), &Refusal::from(base::refusal::Refusal::LeafNotThirtyTwoBytes))?;
    want("a number of 0", SignedHead::parse(wall, 0, &[0_u8; 32], &raw), &Refusal::SequenceNotPositive)?;
    let key = sealer(wall).key();
    if fine("nothing anchored", Anchored::Nothing.publication(&key))? != Publication::Nothing {
        return Err(Failure::unequal("the publication of an empty head store", &Publication::Nothing, "another"));
    }
    want("a latest head signed by another key", Anchored::Latest(signed).publication(&sealer_of_another(wall).key()), &Refusal::HeadSignatureRefused)?;
    want("a key of 31 bytes", sealer_key(&[1_u8; 31]), &Refusal::SealerKeyNotValid)?;
    if fine("its own key's bytes", sealer_key(&key.to_bytes()))? != key {
        return Err(Failure::unequal("a key read back from its bytes", &key, "another key"));
    }
    let (heads, _key) = signed_into(&blocks, wall)?;
    match fine("the latest head", now(heads.latest(wall))?)? {
        Anchored::Latest(latest) if latest.head().sequence() == 2 => Ok(()),
        other @ (Anchored::Nothing | Anchored::Latest(_)) => Err(Failure::unequal("the number of the store's latest head", &2, &other)),
    }
}

#[test]
fn immutable_a_removed_tail_is_named_against_the_signed_head_and_not_without_it() -> Result<(), Failure> {
    let wall = id::issue();
    let (blocks, rows) = chain(wall, 5)?;
    let (heads, key) = signed_into(&blocks, wall)?;
    let anchored = fine("the anchored head", fine("the latest head", now(heads.latest(wall))?)?.publication(&key))?;
    let whole = fine("the whole chain", Chain::of(wall, stored(&blocks)).verify(&rows, &[], &anchored))?;
    exactly("the whole chain against its signed head", whole.findings(), Vec::new())?;
    // The last two commits deleted, rows and blocks: the rows and the blocks agree with each other.
    let cut = blocks.get(..3).ok_or_else(|| Failure::missing("first three blocks", &blocks))?;
    let cut_rows = rows.get(..3).ok_or_else(|| Failure::missing("first three commits", &rows))?;
    let report = fine("the cut chain", Chain::of(wall, stored(cut)).verify(cut_rows, &[], &anchored))?;
    exactly("the last two commits deleted", report.findings(), vec![Finding::<std::convert::Infallible>::TailRemoved { from: 4, to: 5 }])?;
    let blind = fine("the cut chain, no head", Chain::of(wall, stored(cut)).verify(cut_rows, &[], &Publication::Nothing))?;
    exactly("the same deletion with no head to compare: nothing is found", blind.findings(), Vec::new())?;
    // The whole log deleted.
    let none = fine("an empty chain", Chain::of(wall, Vec::new()).verify(&[], &[], &anchored))?;
    exactly("every commit deleted", none.findings(), vec![Finding::<std::convert::Infallible>::TailRemoved { from: 1, to: 5 }])
}

#[test]
fn immutable_a_rolled_back_and_rewritten_tail_is_named_against_the_signed_head() -> Result<(), Failure> {
    let wall = id::issue();
    let (blocks, _rows) = chain(wall, 5)?;
    let (heads, key) = signed_into(&blocks, wall)?;
    let anchored = fine("the anchored head", fine("the latest head", now(heads.latest(wall))?)?.publication(&key))?;
    // Commits 4 and 5 rewritten and chained from block 3 as an attacker with the database would: every block holds together
    // and every row agrees with its block, so only the head out of the database's reach shows it.
    let (rewritten, all_rows) = history(wall, 5, 3, 77)?;
    let report = fine("the rewritten chain", Chain::of(wall, stored(&rewritten)).verify(&all_rows, &[], &anchored))?;
    exactly("commits 4 and 5 rewritten", report.findings(), vec![Finding::<std::convert::Infallible>::BlockChanged { sequence: 5 }])
}

#[test]
fn immutable_a_changed_removed_or_added_row_and_a_changed_block_are_named_against_the_signed_head() -> Result<(), Failure> {
    let wall = id::issue();
    let (blocks, rows) = chain(wall, 4)?;
    let (heads, key) = signed_into(&blocks, wall)?;
    let anchored = fine("the anchored head", fine("the latest head", now(heads.latest(wall))?)?.publication(&key))?;
    let check = |observed: &[Observed<std::convert::Infallible>], held: Vec<Stored>| -> Result<Vec<Finding<std::convert::Infallible>>, Failure> {
        Ok(fine("verifying", Chain::of(wall, held).verify(observed, &[], &anchored))?.findings().to_vec())
    };
    exactly("the clean chain", &check(&rows, stored(&blocks))?, Vec::new())?;
    // A row of commit 2 changed.
    let mut changed = rows.clone();
    let mut one = fine("rows", Observed::<std::convert::Infallible>::at(2))?;
    one.leaf(Table::Transactions, leaf(1)?);
    one.leaf(Table::Transactions, leaf(2)?);
    if let Some(slot) = changed.get_mut(1) {
        *slot = one;
    }
    exactly("a row changed", &check(&changed, stored(&blocks))?, vec![Finding::<std::convert::Infallible>::RowChanged { commit: 2, table: Table::Transactions }])?;
    // A row of commit 3 removed.
    let mut removed = rows.clone();
    let mut short = fine("rows", Observed::<std::convert::Infallible>::at(3))?;
    short.leaf(Table::Transactions, leaf(3000)?);
    if let Some(slot) = removed.get_mut(2) {
        *slot = short;
    }
    exactly("a row removed", &check(&removed, stored(&blocks))?, vec![Finding::<std::convert::Infallible>::RowRemoved { commit: 3, table: Table::Transactions }])?;
    // A row of commit 1 added.
    let mut added = rows.clone();
    let mut more = fine("rows", Observed::<std::convert::Infallible>::at(1))?;
    for number in [1000, 1001, 1002] {
        more.leaf(Table::Transactions, leaf(number)?);
    }
    if let Some(slot) = added.get_mut(0) {
        *slot = more;
    }
    exactly("a row added", &check(&added, stored(&blocks))?, vec![Finding::<std::convert::Infallible>::RowAdded { commit: 1, table: Table::Transactions }])?;
    // The last block rewritten to another history and its rows with it.
    let (swapped_blocks, swapped_rows) = history(wall, 4, 3, 5)?;
    let swapped = stored(&swapped_blocks);
    exactly("the last block rewritten", &check(&swapped_rows, swapped)?, vec![Finding::<std::convert::Infallible>::BlockChanged { sequence: 4 }])?;
    Ok(())
}
