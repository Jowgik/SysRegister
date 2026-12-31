//! The sealer's hold of the head it signed last (design.md E5; `sealer::held`). The founder, 2026-12-03: "yes, fix the sealer before
//! launch", to a sealer that asked S3 for every wall's latest head on every pass, changed or not. The store here counts what it is asked,
//! so each test says how many requests a pass made. Bars: load (a wall with nothing new asks nothing), correct (each new block signed and
//! written once), immutable (a cut or changed log withheld against the held head), atomic (a write that failed leaves nothing held). Each
//! check returns `Result<(), Failure>`; no assert macro (clippy.toml).

use base::id::{self, Uuid};
use base::leaf::{Domain, Field};
use seal::block::{Block, Stored};
use seal::head::{Anchored, Head, HeadSource, SignedHead};
use seal::leaves::Leaves;
use seal::refusal::Refusal;
use seal::table::Table;
use seal::tip::Tip;
use seal::verify::{Chain, Finding};
use seal::wall_root::WallRoot;
use seal::written::Written;
use sealer::held::HeldHeads;
use sealer::signing::{Outcome, Sealer};
use sealer::store::{HeadWriter, MemoryHeads};
use std::convert::Infallible;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use support::failure::Failure;
use support::row::want;

/// What the store was asked: reads of a latest head, and writes.
#[derive(Debug)]
struct Asked {
    reads: AtomicUsize,
    writes: AtomicUsize,
}

impl Asked {
    /// The reads and writes since the last count.
    fn taken(&self) -> (usize, usize) {
        (self.reads.swap(0, Ordering::SeqCst), self.writes.swap(0, Ordering::SeqCst))
    }

    #[track_caller]
    fn want(&self, what: &str, reads: usize, writes: usize) -> Result<(), Failure> {
        let got = self.taken();
        if got == (reads, writes) { Ok(()) } else { Err(Failure::unequal("the reads and the writes asked of the store", &(reads, writes), &got).within(what)) }
    }
}

/// How the store answers the write at one number.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Line {
    /// Every write is taken and answered.
    Whole,
    /// The write at this number is taken, and its answer never comes back.
    AnswerLost(i64),
    /// The write at this number never reaches the store.
    NotReached(i64),
}

/// A store that counts what it is asked, over heads in memory, with a line that fails once at a number.
#[derive(Debug)]
struct Counted {
    heads: MemoryHeads,
    asked: Arc<Asked>,
    line: Line,
}

impl HeadSource for Counted {
    fn latest(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<Anchored, Refusal>> + Send + '_>> {
        let _before = self.asked.reads.fetch_add(1, Ordering::SeqCst);
        self.heads.latest(wall)
    }

    fn at(&self, wall: Uuid, number: i64) -> Pin<Box<dyn Future<Output = Result<Anchored, Refusal>> + Send + '_>> {
        self.heads.at(wall, number)
    }
}

impl Counted {
    fn write(&mut self, head: SignedHead) -> Result<(), Refusal> {
        let _before = self.asked.writes.fetch_add(1, Ordering::SeqCst);
        let number = head.head().sequence();
        match self.line {
            Line::AnswerLost(at) if at == number => {
                self.line = Line::Whole;
                self.heads.write(head)?;
                Err(Refusal::PublishUnreachable)
            }
            Line::NotReached(at) if at == number => {
                self.line = Line::Whole;
                Err(Refusal::PublishUnreachable)
            }
            Line::Whole | Line::AnswerLost(_) | Line::NotReached(_) => self.heads.write(head),
        }
    }
}

impl HeadWriter for Counted {
    fn write_head(&mut self, head: SignedHead) -> Pin<Box<dyn Future<Output = Result<(), Refusal>> + Send + '_>> {
        Box::pin(std::future::ready(self.write(head)))
    }
}

/// The answer of a store in memory: its future is ready when polled once, so no runtime is needed.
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

fn leaf(number: i64) -> Result<[u8; 32], base::refusal::Refusal> {
    Domain::Record.leaf(&[Field::Int(number)])
}

/// Commits 1 to `commits` of `wall`; every commit after `forked_after` is written otherwise, by `salt`.
fn history(wall: Uuid, commits: i64, forked_after: i64, salt: i64) -> Result<Vec<Block>, Failure> {
    let root = fine("an empty wall's root", WallRoot::new())?.root();
    let mut tip = Tip::new(wall);
    let mut blocks = Vec::new();
    for commit in 1..=commits {
        let past = || Failure::overflow("the number of a commit's leaf");
        let base = commit.checked_mul(1000).and_then(|held| held.checked_add(if commit <= forked_after { 0 } else { salt })).ok_or_else(past)?;
        let leaves = fine("leaves", Leaves::parse(vec![leaf(base)?, leaf(base.checked_add(1).ok_or_else(past)?)?]))?;
        let (block, next) = fine("a block", tip.seal(&Written::of(Table::Transactions, leaves), root))?;
        tip = next;
        blocks.push(block);
    }
    Ok(blocks)
}

fn first(blocks: &[Block], count: usize) -> Result<Vec<Stored>, Failure> {
    Ok(blocks.get(..count).ok_or_else(|| Failure::unequal("the least count of blocks", &count, &blocks.len()))?.iter().cloned().map(Block::stored).collect())
}

fn sealer(wall: Uuid) -> Sealer {
    Sealer::for_wall(wall, [7_u8; 32])
}

/// A running sealer's held heads over a counted store that already has `heads`.
fn started(wall: Uuid, heads: MemoryHeads, line: Line) -> (HeldHeads<Counted>, Arc<Asked>) {
    let asked = Arc::new(Asked { reads: AtomicUsize::new(0), writes: AtomicUsize::new(0) });
    (HeldHeads::over(Counted { heads, asked: Arc::clone(&asked), line }, sealer(wall).key()), asked)
}

/// One pass over `wall`'s log, its first `count` blocks.
fn pass(wall: Uuid, blocks: &[Block], count: usize, heads: &mut HeldHeads<Counted>) -> Result<Result<Outcome, Refusal>, Failure> {
    now(sealer(wall).seal_log(Chain::of(wall, first(blocks, count)?), heads))
}

#[track_caller]
fn signs(what: &str, got: Result<Outcome, Refusal>, count: usize) -> Result<(), Failure> {
    match fine(what, got)? {
        Outcome::Signed(signed) if signed == count => Ok(()),
        other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => Err(Failure::unequal("the count of blocks signed", &count, &other).within(what)),
    }
}

/// The heads a sealer wrote for the first `count` blocks, in a store as a sealer that stopped left it.
fn left(wall: Uuid, blocks: &[Block], count: usize) -> Result<MemoryHeads, Failure> {
    let mut heads = MemoryHeads::signed_by(sealer(wall).key());
    signs("the sealer before", now(sealer(wall).seal_log(Chain::of(wall, first(blocks, count)?), &mut heads))?, count)?;
    Ok(heads)
}

/// A sealer started over a wall already signed reads its latest head once; each pass after it with nothing new asks nothing.
#[test]
fn load_a_wall_with_nothing_new_asks_the_store_nothing_after_the_first_pass() -> Result<(), Failure> {
    let wall = id::issue();
    let blocks = history(wall, 7, 7, 0)?;
    let (mut heads, asked) = started(wall, left(wall, &blocks, 5)?, Line::Whole);
    signs("the first pass", pass(wall, &blocks, 5, &mut heads)?, 0)?;
    asked.want("the first pass", 1, 0)?;
    for idle in 1_i32..=100_i32 {
        signs("an idle pass", pass(wall, &blocks, 5, &mut heads)?, 0)?;
        asked.want(&format!("idle pass {idle}"), 0, 0)?;
    }
    signs("two new blocks", pass(wall, &blocks, 7, &mut heads)?, 2)?;
    asked.want("two new blocks", 0, 2)?;
    signs("idle again", pass(wall, &blocks, 7, &mut heads)?, 0)?;
    asked.want("idle again", 0, 0)
}

/// A wall the store has no head of is signed from its first block, and is held from the first pass that reads its latest head.
#[test]
fn correct_a_new_wall_is_signed_once_and_then_held_beside_another_wall() -> Result<(), Failure> {
    let (one, two) = (id::issue(), id::issue());
    let (of_one, of_two) = (history(one, 3, 3, 0)?, history(two, 4, 4, 0)?);
    let (mut heads, asked) = started(one, MemoryHeads::signed_by(sealer(one).key()), Line::Whole);
    signs("the first wall", pass(one, &of_one, 3, &mut heads)?, 3)?;
    asked.want("the first wall", 1, 3)?;
    signs("the first wall, nothing new", pass(one, &of_one, 3, &mut heads)?, 0)?;
    asked.want("the first wall, nothing new", 1, 0)?;
    signs("the second wall", pass(two, &of_two, 4, &mut heads)?, 4)?;
    asked.want("the second wall", 1, 4)?;
    signs("the first wall, held", pass(one, &of_one, 3, &mut heads)?, 0)?;
    asked.want("the first wall, held", 0, 0)
}

/// A log cut, rewritten or rolled back is withheld against the held head with no request, and the log as it was seals on.
#[test]
fn immutable_a_changed_log_is_withheld_against_the_held_head() -> Result<(), Failure> {
    let wall = id::issue();
    let blocks = history(wall, 6, 6, 0)?;
    let (mut heads, asked) = started(wall, left(wall, &blocks, 5)?, Line::Whole);
    signs("the first pass", pass(wall, &blocks, 5, &mut heads)?, 0)?;
    asked.want("the first pass", 1, 0)?;
    match fine("a cut log", pass(wall, &blocks, 3, &mut heads)?)? {
        Outcome::Withheld(report) if report.findings() == [Finding::<Infallible>::TailRemoved { from: 4, to: 5 }] => {}
        other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => return Err(Failure::unequal("the outcome of a cut log", &Finding::<Infallible>::TailRemoved { from: 4, to: 5 }, &other)),
    }
    let rewritten = history(wall, 6, 3, 77)?;
    match fine("a rewritten log", pass(wall, &rewritten, 6, &mut heads)?)? {
        Outcome::Withheld(report) if report.findings() == [Finding::<Infallible>::BlockChanged { sequence: 5 }] => {}
        other @ (Outcome::Signed(_) | Outcome::Withheld(_)) => return Err(Failure::unequal("the outcome of a rewritten log", &Finding::<Infallible>::BlockChanged { sequence: 5 }, &other)),
    }
    asked.want("the withheld logs", 0, 0)?;
    signs("the log as it was, one block on", pass(wall, &blocks, 6, &mut heads)?, 1)?;
    asked.want("the log as it was, one block on", 0, 1)
}

/// A write whose answer was lost, or that never reached the store, leaves nothing held: the next pass asks the store, writes what it has
/// not, and no block is skipped or written as another.
#[test]
fn atomic_a_write_that_failed_leaves_nothing_held_and_the_next_pass_asks_the_store() -> Result<(), Failure> {
    for (line, signed_after) in [(Line::AnswerLost(4), 1), (Line::NotReached(4), 2)] {
        let wall = id::issue();
        let blocks = history(wall, 5, 5, 0)?;
        let (mut heads, asked) = started(wall, left(wall, &blocks, 2)?, line.clone());
        want(&format!("{line:?}"), pass(wall, &blocks, 5, &mut heads)?, &Refusal::PublishUnreachable)?;
        asked.want(&format!("{line:?}, the failed pass"), 1, 2)?;
        signs(&format!("{line:?}, the next pass"), pass(wall, &blocks, 5, &mut heads)?, signed_after)?;
        asked.want(&format!("{line:?}, the next pass"), 1, signed_after)?;
        for block in &blocks {
            match fine("a head at its number", now(heads.at(wall, block.sequence()))?)? {
                Anchored::Latest(head) if *head.head() == Head::of(block) => {}
                other @ (Anchored::Latest(_) | Anchored::Nothing) => return Err(Failure::unequal("the head at the block's number", &Head::of(block), &other).within(&line)),
            }
        }
    }
    Ok(())
}

/// The hold moves forward only: a head the store already has, written again, leaves the latest as it is.
#[test]
fn correct_an_older_head_written_again_does_not_move_the_latest_back() -> Result<(), Failure> {
    let wall = id::issue();
    let blocks = history(wall, 3, 3, 0)?;
    let (mut heads, asked) = started(wall, left(wall, &blocks, 3)?, Line::Whole);
    signs("the first pass", pass(wall, &blocks, 3, &mut heads)?, 0)?;
    let older = fine("the first head", sealer(wall).sign(&Head::of(blocks.first().ok_or_else(|| Failure::missing("first block", &blocks))?)))?;
    fine("the first head again", now(heads.write_head(older))?)?;
    asked.want("the first head again", 1, 1)?;
    match fine("the latest head", now(heads.latest(wall))?)? {
        Anchored::Latest(head) if head.head().sequence() == 3 => asked.want("the latest, held", 0, 0),
        other @ (Anchored::Latest(_) | Anchored::Nothing) => Err(Failure::unequal("the number of the latest head", &3, &other)),
    }
}

/// A latest head another key signed is refused and never held: each pass asks and is refused again, and nothing is written.
#[test]
fn enforced_a_head_of_another_key_is_never_held() -> Result<(), Failure> {
    let wall = id::issue();
    let blocks = history(wall, 3, 3, 0)?;
    let other = Sealer::for_wall(wall, [9_u8; 32]);
    let mut theirs = MemoryHeads::signed_by(other.key());
    signs("the other sealer", now(other.seal_log(Chain::of(wall, first(&blocks, 2)?), &mut theirs))?, 2)?;
    let (mut heads, asked) = started(wall, theirs, Line::Whole);
    for attempt in ["the first pass", "the second pass"] {
        want(attempt, pass(wall, &blocks, 3, &mut heads)?, &Refusal::HeadSignatureRefused)?;
        asked.want(attempt, 1, 0)?;
    }
    Ok(())
}
