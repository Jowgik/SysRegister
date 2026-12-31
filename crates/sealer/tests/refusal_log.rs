//! The log of the units a wall's refused moves name, sealed beside the wall's own blocks (design.md E5; `seal::refusal_log`): the two are
//! signed by one sealer into one head store, each under its own id, and neither's head answers for the other; a log cut below its signed
//! head is withheld while the wall's blocks go on. Each check returns `Result<(), Failure>`; no assert macro (clippy.toml).

use base::id::{self, Uuid};
use base::leaf::{Domain, Field};
use seal::block::{Block, Stored};
use seal::head::{Anchored, HeadSource};
use seal::leaves::Leaves;
use seal::publish::Publication;
use seal::refusal::Refusal;
use seal::refusal_log::log_of;
use seal::table::Table;
use seal::tip::Tip;
use seal::verify::{Chain, Finding};
use seal::wall_root::WallRoot;
use seal::written::Written;
use sealer::signing::{Outcome, Sealer};
use sealer::store::MemoryHeads;
use support::failure::{Failure, same};

/// The answer of a store in memory: its future is ready when polled once, so no runtime is needed.
fn now<T>(future: impl Future<Output = T>) -> Result<T, Failure> {
    match Future::poll(std::pin::pin!(future), &mut std::task::Context::from_waker(std::task::Waker::noop())) {
        std::task::Poll::Ready(done) => Ok(done),
        std::task::Poll::Pending => Err(Failure::missing("answer of the store in memory when asked", "pending")),
    }
}

/// The first `count` blocks of the chain of `of`, each of one leaf.
fn chained(of: Uuid, count: i64) -> Result<Vec<Stored>, Failure> {
    let root = WallRoot::new()?.root();
    let mut tip = Tip::new(of);
    let mut blocks = Vec::new();
    for number in 1..=count {
        let leaves = Leaves::parse(vec![Domain::Record.leaf(&[Field::Int(number)])?])?;
        let (block, next) = tip.seal(&Written::of(Table::Commands, leaves), root)?;
        tip = next;
        blocks.push(Block::stored(block));
    }
    Ok(blocks)
}

/// The number of the latest head `heads` holds of `of`, 0 for none.
fn latest(heads: &MemoryHeads, of: Uuid) -> Result<i64, Failure> {
    Ok(match now(heads.latest(of))?? {
        Anchored::Nothing => 0,
        Anchored::Latest(head) => head.head().sequence(),
    })
}

#[test]
fn isolation_a_walls_log_and_its_blocks_are_signed_apart_and_neither_answers_for_the_other() -> Result<(), Failure> {
    let wall = id::issue();
    let log = log_of(wall)?;
    same("the log's id, derived again", &log_of(wall)?, &log)?;
    if log == wall || log == log_of(id::issue())? {
        return Err(Failure::unequal("the id of the log, its own", &"no wall's and no other log's", &log));
    }
    let sealer = Sealer::for_wall(wall, [7_u8; 32]);
    let mut heads = MemoryHeads::signed_by(sealer.key());
    same("the heads signed of the wall", &now(sealer.seal_log(Chain::of(wall, chained(wall, 3)?), &mut heads))??, &Outcome::Signed(3))?;
    same("the heads signed of the log", &now(sealer.seal_log(Chain::of(log, chained(log, 2)?), &mut heads))??, &Outcome::Signed(2))?;
    same("the latest heads of the wall and of the log", &(latest(&heads, wall)?, latest(&heads, log)?), &(3, 2))?;
    let of_the_log = now(heads.latest(log))??.publication(&sealer.key())?;
    match Chain::of(wall, chained(wall, 3)?).verify_chain(&of_the_log) {
        Err(Refusal::OfAnotherWall) => Ok(()),
        other => Err(Failure::unrefused(&Refusal::OfAnotherWall, &other).within("the wall's blocks against the log's head")),
    }
}

#[test]
fn audited_a_log_cut_below_its_signed_head_is_withheld_and_the_walls_blocks_go_on() -> Result<(), Failure> {
    let wall = id::issue();
    let log = log_of(wall)?;
    let sealer = Sealer::for_wall(wall, [7_u8; 32]);
    let mut heads = MemoryHeads::signed_by(sealer.key());
    same("the heads signed of the log", &now(sealer.seal_log(Chain::of(log, chained(log, 3)?), &mut heads))??, &Outcome::Signed(3))?;
    match now(sealer.seal_log(Chain::of(log, chained(log, 1)?), &mut heads))?? {
        Outcome::Withheld(report) if report.findings() == [Finding::TailRemoved { from: 2, to: 3 }] => {}
        other @ (Outcome::Withheld(_) | Outcome::Signed(_)) => return Err(Failure::unequal("the sealing of a cut log", "withheld, its tail named", &other)),
    }
    same("the heads signed of the wall beside the cut log", &now(sealer.seal_log(Chain::of(wall, chained(wall, 2)?), &mut heads))??, &Outcome::Signed(2))?;
    // The good case beside it: the whole log holds against its head.
    let anchored = now(heads.latest(log))??.publication(&sealer.key())?;
    let whole = Chain::of(log, chained(log, 3)?).verify_chain(&anchored)?;
    if anchored == Publication::Nothing || !whole.findings().is_empty() {
        return Err(Failure::unequal("the whole log against its signed head", "nothing found", &(anchored, whole)));
    }
    Ok(())
}
