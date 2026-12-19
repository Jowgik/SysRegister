//! The sealer (design.md E5; design-gates.md gate 1). It reads the log the store writes, signs each head with its own key and
//! writes the signed head to a head store that is not the record's database; it signs only a log that holds together against
//! the head it signed last. Bars: correct (each block signed once, in order), immutable (a changed, cut or rolled-back log is
//! withheld and the head store left as it was; a written head is never replaced), each refusal beside its good case. Each
//! check returns `Result<(), String>`; no assert macro (clippy.toml).

use base::id::{self, Uuid};
use support::row::want;
use base::leaf::{Domain, Field};
use seal::block::{Block, Stored};
use seal::head::{Anchored, Head, HeadSource};
use seal::leaves::Leaves;
use seal::refusal::Refusal;
use seal::table::Table;
use seal::tip::Tip;
use seal::wall_root::WallRoot;
use seal::verify::Chain;

use seal::written::Written;
use sealer::signing::{Outcome, Sealer};
use sealer::store::MemoryHeads;
use seal::verify::Finding;

/// The answer of a store in memory: its future is ready when polled once, so no runtime is needed. A future that is not
/// ready fails the test by name.
fn now<T>(future: impl std::future::Future<Output = T>) -> Result<T, String> {
    match std::future::Future::poll(std::pin::pin!(future), &mut std::task::Context::from_waker(std::task::Waker::noop())) {
        std::task::Poll::Ready(done) => Ok(done),
        std::task::Poll::Pending => Err(String::from("the store in memory did not answer when asked")),
    }
}

fn fine<T>(what: &str, got: Result<T, Refusal>) -> Result<T, String> {
    got.map_err(|refusal| format!("{what}: refused {refusal:?} ({})", refusal.code()))
}

/// The root of a wall with no unit: the wall's root a block holds where the test says nothing of a wall.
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

fn sealer(wall: Uuid) -> Sealer {
    Sealer::for_wall(wall, [7_u8; 32])
}

/// A head store that takes the first sealer's heads.
fn new_store(wall: Uuid) -> Result<MemoryHeads, String> {
    Ok(MemoryHeads::signed_by(sealer(wall).key()))
}

fn signed(what: &str, got: Result<Outcome, Refusal>) -> Result<usize, String> {
    match fine(what, got)? {
        Outcome::Signed(count) => Ok(count),
        Outcome::Withheld(report) => Err(format!("{what}: withheld, {:?}", report.findings())),
    }
}

fn latest_number(heads: &MemoryHeads, wall: Uuid) -> Result<Option<i64>, String> {
    Ok(match fine("the latest head", now(heads.latest(wall))?)? {
        Anchored::Nothing => None,
        Anchored::Latest(head) => Some(head.head().sequence()),
    })
}

#[test]
fn correct_the_sealer_signs_each_block_once_in_order_and_signs_new_blocks_after() -> Result<(), String> {
    let wall = id::issue();
    let blocks = history(wall, 7, 7, 0)?;
    let mut heads = new_store(wall)?;
    if latest_number(&heads, wall)?.is_some() {
        return Err(String::from("a new store holds a head"));
    }
    let first = blocks.get(..5).ok_or("five blocks")?;
    if signed("five blocks", now(sealer(wall).seal_log(Chain::of(wall, stored(first)), &mut heads))?)? != 5 {
        return Err(String::from("five blocks were not five heads"));
    }
    if latest_number(&heads, wall)? != Some(5) {
        return Err(String::from("the latest head is not number 5"));
    }
    if signed("the same five again", now(sealer(wall).seal_log(Chain::of(wall, stored(first)), &mut heads))?)? != 0 {
        return Err(String::from("a block already signed was signed again"));
    }
    if signed("seven blocks", now(sealer(wall).seal_log(Chain::of(wall, stored(&blocks)), &mut heads))?)? != 2 {
        return Err(String::from("two new blocks were not two new heads"));
    }
    let key = sealer(wall).key();
    match fine("the latest head", now(heads.latest(wall))?)? {
        Anchored::Latest(head) => {
            let last = blocks.last().ok_or("a last block")?;
            let published = fine("its signature", head.published(&key))?;
            if (published.wall(), published.sequence(), published.head()) != (last.wall(), last.sequence(), last.head()) {
                return Err(String::from("the latest head is not the last block's"));
            }
        }
        Anchored::Nothing => return Err(String::from("no latest head after sealing")),
    }
    Ok(())
}

#[test]
fn immutable_a_cut_or_rolled_back_or_changed_log_is_withheld_and_the_store_is_left_as_it_was() -> Result<(), String> {
    let wall = id::issue();
    let blocks = history(wall, 5, 5, 0)?;
    let mut heads = new_store(wall)?;
    let _five = signed("five blocks", now(sealer(wall).seal_log(Chain::of(wall, stored(&blocks)), &mut heads))?)?;
    // The last two commits deleted from the log.
    let cut = blocks.get(..3).ok_or("three blocks")?;
    match fine("a cut log", now(sealer(wall).seal_log(Chain::of(wall, stored(cut)), &mut heads))?)? {
        Outcome::Withheld(report) if report.findings() == [Finding::<std::convert::Infallible>::TailRemoved { from: 4, to: 5 }] => {}
        other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => return Err(format!("the cut log was not withheld as a removed tail: {other:?}")),
    }
    // The tail rewritten and chained from block 3: it holds together, but it is not the history that was signed.
    let rewritten = history(wall, 5, 3, 77)?;
    match fine("a rewritten log", now(sealer(wall).seal_log(Chain::of(wall, stored(&rewritten)), &mut heads))?)? {
        Outcome::Withheld(report) if report.findings() == [Finding::<std::convert::Infallible>::BlockChanged { sequence: 5 }] => {}
        other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => return Err(format!("the rewritten log was not withheld as a changed block: {other:?}")),
    }
    // A block in the middle removed.
    let holed: Vec<Stored> = stored(&blocks).into_iter().filter(|block| block.sequence() != 2).collect();
    match fine("a log with a block removed", now(sealer(wall).seal_log(Chain::of(wall, holed), &mut heads))?)? {
        Outcome::Withheld(_report) => {}
        Outcome::Signed(count) => return Err(format!("a log with a block removed was signed, {count} heads")),
    }
    if latest_number(&heads, wall)? != Some(5) {
        return Err(String::from("a withheld log changed the head store"));
    }
    // Beside them, the log as it was is still sealed and gives nothing new.
    if signed("the log as signed", now(sealer(wall).seal_log(Chain::of(wall, stored(&blocks)), &mut heads))?)? != 0 {
        return Err(String::from("the untouched log was signed again"));
    }
    Ok(())
}

#[test]
fn immutable_the_sealer_does_not_continue_a_log_whose_latest_head_another_key_signed() -> Result<(), String> {
    let wall = id::issue();
    let blocks = history(wall, 3, 3, 0)?;
    let other = Sealer::for_wall(wall, [9_u8; 32]);
    let mut heads = MemoryHeads::signed_by(other.key());
    let _signed = signed("another sealer", now(other.seal_log(Chain::of(wall, stored(&blocks)), &mut heads))?)?;
    want("the first sealer over the other's heads", now(sealer(wall).seal_log(Chain::of(wall, stored(&blocks)), &mut heads))?, Refusal::HeadSignatureRefused)?;
    if signed("the other sealer again", now(other.seal_log(Chain::of(wall, stored(&blocks)), &mut heads))?)? != 0 {
        return Err(String::from("the sealer that signed them was refused its own heads"));
    }
    // A store takes only the heads of the key it was made for.
    let mut mine = new_store(wall)?;
    want("heads of another key written to the first sealer's store", now(other.seal_log(Chain::of(wall, stored(&blocks)), &mut mine))?, Refusal::HeadSignatureRefused)?;
    if latest_number(&mine, wall)?.is_some() {
        return Err(String::from("a store took a head another key signed"));
    }
    Ok(())
}

#[test]
fn correct_a_publisher_keeps_one_head_for_a_number_and_gives_back_the_latest() -> Result<(), String> {
    let wall = id::issue();
    let blocks = history(wall, 3, 3, 0)?;
    let rewritten = history(wall, 3, 1, 77)?;
    let heads_of = |blocks: &[Block]| -> Result<Vec<seal::head::SignedHead>, String> {
        blocks.iter().map(|block| fine("a signed head", sealer(wall).sign(&Head::of(block)))).collect()
    };
    let (first, other) = (heads_of(&blocks)?, heads_of(&rewritten)?);
    let mut store = new_store(wall)?;
    if latest_number(&store, wall)?.is_some() {
        return Err(String::from("a wall with nothing published has a latest"));
    }
    let (one, two, three) = (first.first().ok_or("head 1")?, first.get(1).ok_or("head 2")?, first.get(2).ok_or("head 3")?);
    want("head 2 first", store.write(two.clone()), Refusal::PublishRefused)?;
    fine("head 1", store.write(one.clone()))?;
    fine("head 1 again", store.write(one.clone()))?;
    want("head 3 before head 2", store.write(three.clone()), Refusal::PublishRefused)?;
    fine("head 2", store.write(two.clone()))?;
    want("another head for number 2", store.write(other.get(1).ok_or("another head 2")?.clone()), Refusal::PublishConflict)?;
    fine("head 3", store.write(three.clone()))?;
    if latest_number(&store, wall)? != Some(3) {
        return Err(String::from("the latest head is not number 3"));
    }
    Ok(())
}
