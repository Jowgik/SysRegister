//! The sealer (design.md E5; design-gates.md gate 1). It reads the log the store writes, signs each head with its own key and
//! writes the signed head to a head store that is not the record's database; it signs only a log that holds together against
//! the head it signed last. Bars: correct (each block signed once, in order), immutable (a changed, cut or rolled-back log is
//! withheld and the head store left as it was; a written head is never replaced), each refusal beside its good case. Each
//! check returns `Result<(), Failure>`; no assert macro (clippy.toml).

use base::id::{self, Uuid};
use support::failure::Failure;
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
fn now<T>(future: impl Future<Output = T>) -> Result<T, Failure> {
    match Future::poll(std::pin::pin!(future), &mut std::task::Context::from_waker(std::task::Waker::noop())) {
        std::task::Poll::Ready(done) => Ok(done),
        std::task::Poll::Pending => Err(Failure::missing("answer of the store in memory when asked", "pending")),
    }
}

#[track_caller]
fn fine<T>(what: &str, got: Result<T, Refusal>) -> Result<T, Failure> {
    match got {
        Ok(made) => Ok(made),
        Err(refusal) => Err(Failure::from(refusal).within(what)),
    }
}

/// The root of a wall with no unit: the wall's root a block holds where the test says nothing of a wall.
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

fn sealer(wall: Uuid) -> Sealer {
    Sealer::for_wall(wall, [7_u8; 32])
}

/// A head store that takes the first sealer's heads.
fn new_store(wall: Uuid) -> MemoryHeads {
    MemoryHeads::signed_by(sealer(wall).key())
}

#[track_caller]
fn signed(what: &str, got: Result<Outcome, Refusal>) -> Result<usize, Failure> {
    match fine(what, got)? {
        Outcome::Signed(count) => Ok(count),
        Outcome::Withheld(report) => Err(Failure::missing("signed log", report.findings()).within(what)),
    }
}

fn latest_number(heads: &MemoryHeads, wall: Uuid) -> Result<Option<i64>, Failure> {
    Ok(match fine("the latest head", now(heads.latest(wall))?)? {
        Anchored::Nothing => None,
        Anchored::Latest(head) => Some(head.head().sequence()),
    })
}

#[test]
fn correct_the_sealer_signs_each_block_once_in_order_and_signs_new_blocks_after() -> Result<(), Failure> {
    let wall = id::issue();
    let blocks = history(wall, 7, 7, 0)?;
    let mut heads = new_store(wall);
    if latest_number(&heads, wall)?.is_some() {
        return Err(Failure::unequal("the latest head of a new store", &None::<i64>, &latest_number(&heads, wall)?));
    }
    let first = blocks.get(..5).ok_or_else(|| Failure::missing("five blocks", &blocks))?;
    let five = signed("five blocks", now(sealer(wall).seal_log(Chain::of(wall, stored(first)), &mut heads))?)?;
    if five != 5 {
        return Err(Failure::unequal("the heads of five blocks", &5, &five));
    }
    if latest_number(&heads, wall)? != Some(5) {
        return Err(Failure::unequal("the number of the latest head", &Some(5), &latest_number(&heads, wall)?));
    }
    let again = signed("the same five again", now(sealer(wall).seal_log(Chain::of(wall, stored(first)), &mut heads))?)?;
    if again != 0 {
        return Err(Failure::unequal("the heads of blocks already signed", &0, &again));
    }
    let two = signed("seven blocks", now(sealer(wall).seal_log(Chain::of(wall, stored(&blocks)), &mut heads))?)?;
    if two != 2 {
        return Err(Failure::unequal("the heads of two new blocks", &2, &two));
    }
    let key = sealer(wall).key();
    match fine("the latest head", now(heads.latest(wall))?)? {
        Anchored::Latest(head) => {
            let last = blocks.last().ok_or_else(|| Failure::missing("last block", &blocks))?;
            let published = fine("its signature", head.published(&key))?;
            let (got, want) = ((published.wall(), published.sequence(), published.head()), (last.wall(), last.sequence(), last.head()));
            if got != want {
                return Err(Failure::unequal("the latest head, the last block's", &want, &got));
            }
        }
        Anchored::Nothing => return Err(Failure::missing("latest head after sealing", &Anchored::Nothing)),
    }
    Ok(())
}

#[test]
fn immutable_a_cut_or_rolled_back_or_changed_log_is_withheld_and_the_store_is_left_as_it_was() -> Result<(), Failure> {
    let wall = id::issue();
    let blocks = history(wall, 5, 5, 0)?;
    let mut heads = new_store(wall);
    let _five = signed("five blocks", now(sealer(wall).seal_log(Chain::of(wall, stored(&blocks)), &mut heads))?)?;
    // The last two commits deleted from the log.
    let cut = blocks.get(..3).ok_or_else(|| Failure::missing("three blocks", &blocks))?;
    match fine("a cut log", now(sealer(wall).seal_log(Chain::of(wall, stored(cut)), &mut heads))?)? {
        Outcome::Withheld(report) if report.findings() == [Finding::<std::convert::Infallible>::TailRemoved { from: 4, to: 5 }] => {}
        other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => return Err(Failure::unequal("the outcome of a cut log", &Finding::<std::convert::Infallible>::TailRemoved { from: 4, to: 5 }, &other)),
    }
    // The tail rewritten and chained from block 3: it holds together, but it is not the history that was signed.
    let rewritten = history(wall, 5, 3, 77)?;
    match fine("a rewritten log", now(sealer(wall).seal_log(Chain::of(wall, stored(&rewritten)), &mut heads))?)? {
        Outcome::Withheld(report) if report.findings() == [Finding::<std::convert::Infallible>::BlockChanged { sequence: 5 }] => {}
        other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => return Err(Failure::unequal("the outcome of a rewritten log", &Finding::<std::convert::Infallible>::BlockChanged { sequence: 5 }, &other)),
    }
    // A block in the middle removed.
    let holed: Vec<Stored> = stored(&blocks).into_iter().filter(|block| block.sequence() != 2).collect();
    match fine("a log with a block removed", now(sealer(wall).seal_log(Chain::of(wall, holed), &mut heads))?)? {
        Outcome::Withheld(_report) => {}
        Outcome::Signed(count) => return Err(Failure::unequal("the outcome of a log with a block removed", "withheld", &Outcome::Signed(count))),
    }
    if latest_number(&heads, wall)? != Some(5) {
        return Err(Failure::unequal("the latest head after a withheld log", &Some(5), &latest_number(&heads, wall)?));
    }
    // Beside them, the log as it was is still sealed and gives nothing new.
    let again = signed("the log as signed", now(sealer(wall).seal_log(Chain::of(wall, stored(&blocks)), &mut heads))?)?;
    if again != 0 {
        return Err(Failure::unequal("the heads of the untouched log", &0, &again));
    }
    Ok(())
}

#[test]
fn immutable_the_sealer_does_not_continue_a_log_whose_latest_head_another_key_signed() -> Result<(), Failure> {
    let wall = id::issue();
    let blocks = history(wall, 3, 3, 0)?;
    let other = Sealer::for_wall(wall, [9_u8; 32]);
    let mut heads = MemoryHeads::signed_by(other.key());
    let _signed = signed("another sealer", now(other.seal_log(Chain::of(wall, stored(&blocks)), &mut heads))?)?;
    want("the first sealer over the other's heads", now(sealer(wall).seal_log(Chain::of(wall, stored(&blocks)), &mut heads))?, &Refusal::HeadSignatureRefused)?;
    let again = signed("the other sealer again", now(other.seal_log(Chain::of(wall, stored(&blocks)), &mut heads))?)?;
    if again != 0 {
        return Err(Failure::unequal("the new heads of the sealer that signed them", &0, &again));
    }
    // A store takes only the heads of the key it was made for.
    let mut mine = new_store(wall);
    want("heads of another key written to the first sealer's store", now(other.seal_log(Chain::of(wall, stored(&blocks)), &mut mine))?, &Refusal::HeadSignatureRefused)?;
    if latest_number(&mine, wall)?.is_some() {
        return Err(Failure::unequal("the latest head of a store that refused the heads of another key", &None::<i64>, &latest_number(&mine, wall)?));
    }
    Ok(())
}

#[test]
fn correct_a_publisher_keeps_one_head_for_a_number_and_gives_back_the_latest() -> Result<(), Failure> {
    let wall = id::issue();
    let blocks = history(wall, 3, 3, 0)?;
    let rewritten = history(wall, 3, 1, 77)?;
    let heads_of = |blocks: &[Block]| -> Result<Vec<seal::head::SignedHead>, Failure> {
        blocks.iter().map(|block| fine("a signed head", sealer(wall).sign(&Head::of(block)))).collect()
    };
    let (first, other) = (heads_of(&blocks)?, heads_of(&rewritten)?);
    let mut store = new_store(wall);
    if latest_number(&store, wall)?.is_some() {
        return Err(Failure::unequal("the latest head of a wall with nothing published", &None::<i64>, &latest_number(&store, wall)?));
    }
    let nth = |index: usize| first.get(index).ok_or_else(|| Failure::missing("head at this index", &(index, &first)));
    let (one, two, three) = (nth(0)?, nth(1)?, nth(2)?);
    want("head 2 first", store.write(two.clone()), &Refusal::PublishRefused)?;
    fine("head 1", store.write(one.clone()))?;
    fine("head 1 again", store.write(one.clone()))?;
    want("head 3 before head 2", store.write(three.clone()), &Refusal::PublishRefused)?;
    fine("head 2", store.write(two.clone()))?;
    want("another head for number 2", store.write(other.get(1).ok_or_else(|| Failure::missing("another head 2", &other))?.clone()), &Refusal::PublishConflict)?;
    fine("head 3", store.write(three.clone()))?;
    if latest_number(&store, wall)? != Some(3) {
        return Err(Failure::unequal("the number of the latest head", &Some(3), &latest_number(&store, wall)?));
    }
    Ok(())
}
