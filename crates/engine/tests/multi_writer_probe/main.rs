//! The multi-writer probe (defect row 18a; the founder's "ok" of 2026-12-06 against "May the multi-writer probe be built and
//! run now?", and "Run the probe. No ruling on B yet. I decide after the numbers." of the same day). One wall, several engine
//! writers on it at once, competing callers behind a barrier, and the five bars the row names measured: 2 deterministic,
//! 8 isolation, 9 concurrency, 11 compile proof, 14 load. Every reading prints PASS or FAILED with the numbers it measured;
//! the runner itself ends green so the log is kept, and each verdict is its printed line (probe-lane.patch, 2026-12-07).
//!
//! 2 deterministic: the wall's blocks are numbered 1 to n with no gap, the record rebuilds the last block's root, the seal
//!   verifies, and every stored command run again in commit order on a second database gives 0 findings (`Record::check`).
//! 8 isolation: a second writer for the open wall on the same engine is refused `WallAlreadyOpen`; readers polling while the
//!   writers run see no version before its transaction and no gap in the chain of blocks.
//! 9 concurrency: 4 writers on one wall, 20 repeats behind a barrier; every ask is answered Applied or by the key on
//!   (wall, sequence), never by a deadlock (40P01), a lock timeout or a serialization failure, and no write is lost or doubled.
//! 11 compile proof: the shape adds no type, so the compiler has no new wrong state to refuse; the shipped one-writer types'
//!   proof is `tests/compile-proof`, run by the build. Printed N/A with that reason, never counted as a pass.
//! 14 load: a release measurement, as the repo's load bars are (`scripts/box/load.env`): 4 engine writers on the one wall,
//!   behind a barrier, 10,000 sales, each retried on the (wall, sequence) key it loses, so the reading is the shape's applied
//!   rate; sales a second and p50 and p99 printed against R15's floor (500 writes a second, p99 50 ms). The plain side is the
//!   same box's `speed_plain` bar (`bars load_a_sale_written_plain_and_through_the_engine_side_by_side`), kept beside this
//!   log: this rate against that one is design.md section 14's measured line. A debug build prints N/A with the release
//!   command, since a debug rate is under the floor by the build alone.
//!
//! This is a measurement, not a shape: it reads the shipped engine through its public path and changes no product code.

use base::id::Uuid;
use engine::cause::Cause;
use engine::outcome::Outcome;
use engine::recorded::Record;
use engine::refusal::Refusal;
use engine::sealing::{BlockColumn, BlockRow};
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use fixture::lane::{connect, count, recorded, rows, Lane};
use fixture::mounted::{one, Mounting as _};
use fixture::outcome::run;
use fixture::shared::STOCK;
use fixture::world::World;
use seal::publish::Publication;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use store::record::start::StartColumn;
use store::record::state::VersionColumn;
use support::failure::Failure;
use tokio::sync::Barrier;
use tokio::task::JoinHandle;
use transaction::Header;

/// The engine writers on the one wall at once.
const WRITERS: usize = 4;
/// The rounds behind the barrier: bar 9 asks for 20 or more.
const ROUNDS: usize = 20;
/// The readers polling the record while the writers run.
const READERS: usize = 3;
/// Bar 14's sales each and items, as the engine's own speed bar measures them; the writers are `WRITERS`, the same race as
/// bar 9, so the load is the shape's.
const SALES_PER_WRITER: usize = 2_500;
/// The most times one sale may lose the (wall, sequence) key before the reading is a failure, never an endless retry.
const TRIES: usize = 10_000;
const ITEMS: usize = 200;
/// R15's floor: 500 writes a second and a p99 write of 50 ms.
const FLOOR_WRITES_A_SECOND: u128 = 500;
const FLOOR_P99_MICROS: u128 = 50_000;

/// A count that must not wrap.
fn plus(held: usize, more: usize) -> Result<usize, Failure> {
    held.checked_add(more).ok_or_else(|| Failure::overflow("a count"))
}

/// Print a reading as passed or failed, and count its failure.
fn report(name: &str, reading: Result<String, Failure>, failed: &mut usize) -> Result<(), Failure> {
    match reading {
        Ok(line) => support::say!("reading {name}: PASS {line}"),
        Err(why) => {
            support::say!("reading {name}: FAILED {why}");
            *failed = plus(*failed, 1)?;
        }
    }
    Ok(())
}

/// A hash as its 64 hex characters.
fn hex32(bytes: [u8; 32]) -> String {
    bytes.iter().fold(String::with_capacity(64), |mut text, byte| {
        text.extend([format!("{byte:02x}")]);
        text
    })
}

/// The rows of the five tables an applied start adds one to.
#[derive(Debug)]
struct Counts {
    starts: i64,
    versions: i64,
    transactions: i64,
    triggers: i64,
    blocks: i64,
}

/// How many rows each table holds, read through the wall's own writer.
async fn counts(lane: &Lane, writer: &Writer) -> Result<Counts, Failure> {
    Ok(Counts {
        starts: count(&lane.walls, writer, StartColumn::Table).await?,
        versions: count(&lane.walls, writer, VersionColumn::Table).await?,
        transactions: count(&lane.walls, writer, store::transaction::Column::Table).await?,
        triggers: count(&lane.walls, writer, store::trigger::Column::Table).await?,
        blocks: count(&lane.walls, writer, BlockColumn::Table).await?,
    })
}

/// `label` grew from `was` to `now`, by exactly `want`; or why not.
fn grew(label: &str, was: i64, now: i64, want: i64) -> Result<(), Failure> {
    let grown = now.checked_sub(was).ok_or_else(|| Failure::overflow("the rows after less the rows before").within(&(label, was, now)))?;
    if grown == want { Ok(()) } else { Err(Failure::unequal("the rows a table grew by, one an act applied", &want, &grown).within(label)) }
}

/// What a reader saw while the writers ran.
#[derive(Debug)]
struct Seen {
    worst_unpaired: usize,
    gaps: usize,
    reads: usize,
}

/// The race and what its readers saw.
#[derive(Debug)]
struct Raced {
    writers: usize,
    rounds: usize,
    applied: usize,
    conflicts: usize,
    /// Each other answer, with its round.
    others: Vec<(usize, Result<Outcome, Refusal>)>,
    before: Counts,
    after: Counts,
    seen: Seen,
}

/// One engine over the wall's database, holding the same wall keys as the first engine: a second writer cannot be refused by
/// the first process, which is what lets several writers hold one wall at once (attack/race.rs).
async fn second_engine(lane: &Lane) -> Result<Walls, Failure> {
    connect(&lane.url, 16, Arc::clone(&lane.keys)).await
}

/// Bar 8: a second writer for the open wall on the same engine is refused `WallAlreadyOpen`.
async fn same_engine_refused(walls: &Walls, header: &Header<Cause, base::mark::Read>) -> Result<String, Failure> {
    match walls.open(header, Clock::System).await {
        Err(Refusal::WallAlreadyOpen) => Ok(String::from("the second writer on the same engine is refused WallAlreadyOpen; the one writer is ordered")),
        Ok(started) => Err(Failure::unrefused(&Refusal::WallAlreadyOpen, &started).within("a second writer started for a wall already open")),
        Err(other) => Err(Failure::unrefused(&Refusal::WallAlreadyOpen, &other).within("the second writer, refused as another")),
    }
}

/// A reader's turns: the blocks first, then the versions and their transactions, so a version whose transaction is missing is a
/// row seen before its commit; the blocks' numbers must always be a prefix of the chain.
async fn poll(walls: Arc<Walls>, writer: Writer, done: Arc<AtomicBool>) -> Result<Seen, Failure> {
    let mut seen = Seen { worst_unpaired: 0, gaps: 0, reads: 0 };
    while !done.load(Ordering::SeqCst) {
        let blocks: Vec<BlockRow<base::mark::Read>> = rows(&walls, &writer, BlockColumn::Table).await?;
        let versions: Vec<record::state::VersionRow<base::mark::Read>> = rows(&walls, &writer, VersionColumn::Table).await?;
        let headers: Vec<Header<Cause, base::mark::Read>> = rows(&walls, &writer, store::transaction::Column::Table).await?;
        let sequences: BTreeSet<i64> = blocks.iter().map(BlockRow::sequence).collect();
        if let Some(most) = sequences.iter().next_back().copied() {
            let held = i64::try_from(sequences.len())?;
            if held != most {
                seen.gaps = plus(seen.gaps, 1)?;
            }
        }
        let known: BTreeSet<Uuid> = headers.iter().map(Header::id).collect();
        let unpaired = versions.iter().filter(|version| !known.contains(&version.tx())).count();
        seen.worst_unpaired = seen.worst_unpaired.max(unpaired);
        seen.reads = plus(seen.reads, 1)?;
    }
    Ok(seen)
}

/// The race: several engines' writers on the one wall, `ROUNDS` times, each writer's ask behind a barrier; readers poll all the
/// while. Returns what each ask got and how the record grew.
async fn exercise(world: &World, lane: &Lane, first: Writer, header: &Header<Cause, base::mark::Read>) -> Result<Raced, Failure> {
    // One engine cannot hold two writers of a wall, so every other writer comes from an engine of its own over the same
    // database and keys. The engines stay alive for the whole race.
    let mut engines: Vec<Walls> = Vec::new();
    let mut writers: Vec<Writer> = vec![first.clone()];
    for _extra in 1..WRITERS {
        let engine = second_engine(lane).await?;
        let writer = engine.open(header, Clock::System).await?;
        engines.push(engine);
        writers.push(writer);
    }
    let before = counts(lane, &first).await?;
    let done = Arc::new(AtomicBool::new(false));
    let readers: Vec<JoinHandle<Result<Seen, Failure>>> = (0..READERS)
        .map(|_reader| tokio::spawn(poll(Arc::clone(&lane.walls), first.clone(), Arc::clone(&done))))
        .collect();
    let mut applied = 0_usize;
    let mut conflicts = 0_usize;
    let mut others: Vec<(usize, Result<Outcome, Refusal>)> = Vec::new();
    for round in 0..ROUNDS {
        let gate = Arc::new(Barrier::new(writers.len()));
        let mut handles: Vec<JoinHandle<Result<Outcome, Refusal>>> = Vec::new();
        for writer in writers.iter().cloned() {
            let command = world.start(World::sides(true, true))?.0;
            let (writer, gate) = (writer, Arc::clone(&gate));
            handles.push(tokio::spawn(async move {
                let _turn = gate.wait().await;
                writer.apply(command).await
            }));
        }
        for handle in handles {
            let answer = handle.await?;
            match answer {
                Ok(Outcome::Applied(_)) => applied = plus(applied, 1)?,
                Err(Refusal::UniqueViolation(_)) => conflicts = plus(conflicts, 1)?,
                other => others.push((round, other)),
            }
        }
    }
    done.store(true, Ordering::SeqCst);
    let mut seen = Seen { worst_unpaired: 0, gaps: 0, reads: 0 };
    for reader in readers {
        let held = reader.await??;
        seen.worst_unpaired = seen.worst_unpaired.max(held.worst_unpaired);
        seen.gaps = seen.gaps.max(held.gaps);
        seen.reads = plus(seen.reads, held.reads)?;
    }
    let after = counts(lane, &first).await?;
    drop(engines);
    Ok(Raced { writers: writers.len(), rounds: ROUNDS, applied, conflicts, others, before, after, seen })
}

impl Raced {
    /// Bar 9: every ask got one answer, Applied or the key's refusal; the units grew by the applied acts; and no other refusal
    /// came back, so no deadlock, lock timeout or serialization failure.
    fn concurrency(&self) -> Result<String, Failure> {
        let asks = self.writers.checked_mul(self.rounds).ok_or_else(|| Failure::overflow("the count of asks"))?;
        let answered = self.applied.checked_add(self.conflicts).and_then(|some| some.checked_add(self.others.len())).ok_or_else(|| Failure::overflow("the count of answers"))?;
        if answered != asks {
            return Err(Failure::unequal("the answers, one an ask", &asks, &answered));
        }
        if !self.others.is_empty() {
            return Err(Failure::standing("answer that is neither an applied act nor the key's refusal", &self.others));
        }
        if self.conflicts == 0 {
            return Err(Failure::unequal("the times the writers met the key on (wall, sequence), or the race did not happen", "1 or more", &self.conflicts));
        }
        let applied = i64::try_from(self.applied)?;
        for (label, was, now) in [
            ("starts", self.before.starts, self.after.starts),
            ("versions", self.before.versions, self.after.versions),
            ("transactions", self.before.transactions, self.after.transactions),
            ("triggers", self.before.triggers, self.after.triggers),
            ("blocks", self.before.blocks, self.after.blocks),
        ] {
            grew(label, was, now, applied)?;
        }
        Ok(format!(
            "{} writers on one wall, {} rounds: {} applied, {} refused by (wall, sequence), 0 deadlock, 0 lock timeout, 0 serialization failure; units grew by {applied}",
            self.writers, self.rounds, self.applied, self.conflicts
        ))
    }
}

/// Bar 8: no reader saw a version before its transaction, the chain of blocks never had a gap, and the readers ran.
fn no_uncommitted(raced: &Raced) -> Result<String, Failure> {
    if raced.seen.reads == 0 {
        return Err(Failure::unequal("the reads made while the writers ran", "1 or more", &raced.seen.reads));
    }
    if raced.seen.worst_unpaired == 0 && raced.seen.gaps == 0 {
        Ok(format!("{} reads during the rounds saw 0 versions before their transaction and 0 chain gaps", raced.seen.reads))
    } else {
        Err(Failure::unequal("the versions seen before their commit and the chain gaps", &(0_usize, 0_usize), &raced.seen))
    }
}

/// Bar 2: the blocks are a total order with no gap, the record rebuilds the last block's root, the seal verifies, and the
/// record replayed in commit order on a second database gives 0 findings.
async fn deterministic(lane: &Lane, writer: &Writer) -> Result<String, Failure> {
    let record = Record::read(&lane.walls, writer).await?;
    let (recovery, findings) = record.recover()?;
    let mut blocks: Vec<BlockRow<base::mark::Read>> = rows(&lane.walls, writer, BlockColumn::Table).await?;
    blocks.sort_by_key(BlockRow::sequence);
    let last = blocks.last().ok_or_else(|| Failure::missing("block of the wall", &blocks))?;
    let mut sequences: Vec<i64> = blocks.iter().map(BlockRow::sequence).collect();
    sequences.sort_unstable();
    let want: Vec<i64> = (1..=i64::try_from(sequences.len())?).collect();
    if sequences != want {
        return Err(Failure::unequal("the numbers of the blocks, with no gap or fork", &want, &sequences));
    }
    if last.wall_root() != recovery.root() {
        return Err(Failure::unequal("the root the last block holds, the one the record rebuilds", &hex32(recovery.root()), &hex32(last.wall_root())));
    }
    if !findings.is_empty() {
        return Err(Failure::standing("finding of the record's own rebuild", &findings));
    }
    let sealed = lane.walls.verify(writer, &Publication::Nothing).await?;
    if !sealed.findings().is_empty() {
        return Err(Failure::standing("finding of the seal over the wall's blocks", sealed.findings()).within(&("blocks", sealed.blocks())));
    }
    let rerun = lane.sharing().await?;
    let replay = record.check(&rerun.walls).await?;
    if !replay.is_empty() {
        return Err(Failure::standing("finding of the replay on a second database", &replay));
    }
    Ok(format!(
        "{} acts in {} blocks, root {} rebuilt, seal {} findings, replay on a second database 0 findings",
        record.acts().len(),
        sequences.len(),
        hex32(recovery.root()),
        sealed.findings().len()
    ))
}

/// What one side measured.
#[derive(Debug)]
struct Measured {
    sales: usize,
    elapsed: Duration,
    latencies: Vec<Duration>,
}

impl Measured {
    fn percentile(&self, per_hundred: usize) -> Result<u128, Failure> {
        let mut sorted: Vec<Duration> = self.latencies.clone();
        sorted.sort_unstable();
        let place = sorted.len().checked_mul(per_hundred).and_then(|scaled| scaled.checked_div(100)).ok_or_else(|| Failure::overflow("the place of a percentile"))?;
        let place = place.min(sorted.len().checked_sub(1).ok_or_else(|| Failure::missing("latency measured", &sorted))?);
        sorted.get(place).map(Duration::as_micros).ok_or_else(|| Failure::missing("latency measured at this place, of this many", &(place, sorted.len())))
    }

    fn line(&self, side: &str) -> Result<String, Failure> {
        let per_second = u128::try_from(self.sales)?.checked_mul(1_000_000).and_then(|scaled| scaled.checked_div(self.elapsed.as_micros().max(1))).ok_or_else(|| Failure::overflow("the sales a second"))?;
        Ok(format!(
            "{side}: {} sales in {} ms, {per_second} sales a second, p50 {} us, p99 {} us",
            self.sales,
            self.elapsed.as_millis(),
            self.percentile(50)?,
            self.percentile(99)?
        ))
    }
}

/// What one writer measured in bar 14: each applied sale's latency and how many sales lost the (wall, sequence) key.
#[derive(Debug)]
struct Sales {
    times: Vec<Duration>,
    retried: usize,
}

/// Bar 14: the same sale through the multi-writer shape, `WRITERS` engine writers on the one wall behind a barrier, each sale
/// retried on the (wall, sequence) key it loses, so the reading is the acts the shape actually applies; sales a second and p50
/// and p99 printed against R15's floor. The plain side is the same box's `speed_plain` bar; this rate against that one is
/// design.md section 14's line. The cell's 10 companies and 200,000 units are `bars load_`, a bar 14 run of its own.
async fn speed(lane: &Lane, header: &Header<Cause, base::mark::Read>, world: World, setup: Writer) -> Result<String, Failure> {
    let mut items: Vec<Uuid> = Vec::new();
    for _item in 0..ITEMS {
        items.push(world.began(&setup, World::sides(false, true), STOCK, "an item").await?);
    }
    let mut buyers: Vec<Uuid> = Vec::new();
    for _buyer in 0..WRITERS {
        buyers.push(world.began(&setup, World::sides(false, true), 0, "a buyer").await?);
    }
    // Every racer is an engine of its own over the one wall's database and keys, opened after the setup so each holds its tip.
    let mut engines: Vec<Walls> = Vec::new();
    let mut writers: Vec<Writer> = Vec::new();
    for _writer in 0..WRITERS {
        let engine = second_engine(lane).await?;
        let writer = engine.open(header, Clock::System).await?;
        engines.push(engine);
        writers.push(writer);
    }
    let items = Arc::new(items);
    let gate = Arc::new(Barrier::new(WRITERS));
    let started = Instant::now();
    let mut handles: Vec<JoinHandle<Result<Sales, Failure>>> = Vec::new();
    for (writer_place, writer) in writers.into_iter().enumerate() {
        let (world, gate, items) = (world.clone(), Arc::clone(&gate), Arc::clone(&items));
        let buyer = buyers.get(writer_place).copied().ok_or_else(|| Failure::missing("buyer of this writer", &(writer_place, &buyers)))?;
        handles.push(tokio::spawn(async move {
            let _turn = gate.wait().await;
            let mut latencies = Vec::with_capacity(SALES_PER_WRITER);
            let mut conflicts = 0_usize;
            for sale in 0..SALES_PER_WRITER {
                let place = sale.checked_mul(WRITERS).and_then(|scaled| scaled.checked_add(writer_place)).and_then(|at| at.checked_rem(ITEMS)).ok_or_else(|| Failure::overflow("the place of the item of a sale"))?;
                let item = items.get(place).copied().ok_or_else(|| Failure::missing("item at this place, of this many", &(place, items.len())))?;
                let began = Instant::now();
                let mut tries = 0_usize;
                loop {
                    tries = plus(tries, 1)?;
                    if tries > TRIES {
                        return Err(Failure::unequal("the times a sale lost the (wall, sequence) key, at most", &TRIES, &tries));
                    }
                    let command = world.command("a sale", vec![world.path(1, item, buyer)?])?;
                    match writer.apply(command).await {
                        Ok(Outcome::Applied(_)) => {
                            latencies.push(began.elapsed());
                            break;
                        }
                        Err(Refusal::UniqueViolation(_)) => conflicts = plus(conflicts, 1)?,
                        other => return Err(Failure::unequal("the outcome of a sale through the engine", "Applied", &other)),
                    }
                }
            }
            Ok(Sales { times: latencies, retried: conflicts })
        }));
    }
    let mut measured = Measured { sales: 0, elapsed: Duration::ZERO, latencies: Vec::new() };
    let mut conflicts = 0_usize;
    for handle in handles {
        let sales = handle.await??;
        measured.latencies.extend(sales.times);
        conflicts = plus(conflicts, sales.retried)?;
    }
    measured.elapsed = started.elapsed();
    measured.sales = measured.latencies.len();
    drop(engines);
    let told = measured.line("through the multi-writer shape")?;
    let per_second = u128::try_from(measured.sales)?.checked_mul(1_000_000).and_then(|scaled| scaled.checked_div(measured.elapsed.as_micros().max(1))).ok_or_else(|| Failure::overflow("the sales a second"))?;
    let p99 = measured.percentile(99)?;
    if per_second < FLOOR_WRITES_A_SECOND {
        return Err(Failure::unequal("the writes a second, at or over R15's floor", &FLOOR_WRITES_A_SECOND, &per_second).within(&told));
    }
    if p99 > FLOOR_P99_MICROS {
        return Err(Failure::unequal("the p99 in microseconds, at or under R15's 50 ms", &FLOOR_P99_MICROS, &p99).within(&told));
    }
    Ok(format!("{told}, {conflicts} sales retried on the (wall, sequence) key; the plain side is the same box's speed_plain bar, kept beside this log"))
}

#[test]
fn probe_the_multi_writer_shape_on_five_bars() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, first) = one(&mut world).await?;
        let lane = Arc::new(lane);
        let header = recorded(&lane.walls, &first).await?;
        let mut failed = 0_usize;

        report("bar 8 second writer on one engine", same_engine_refused(&lane.walls, &header).await, &mut failed)?;
        let raced = exercise(&world, &lane, first.clone(), &header).await?;
        report("bar 9 concurrency", raced.concurrency(), &mut failed)?;
        report("bar 8 isolation", no_uncommitted(&raced), &mut failed)?;
        report("bar 2 determinism", deterministic(&lane, &first).await, &mut failed)?;
        support::say!("reading bar 11 compile proof: N/A the multi-writer shape adds no type, so the compiler has no new wrong state to refuse; the shipped one-writer types' proof is tests/compile-proof, run by the build");
        if cfg!(debug_assertions) {
            support::say!("reading bar 14 load: N/A the load bars are a release measurement (scripts/box/load.env); run `cargo test --release --test multi_writer_probe -- --nocapture`");
        } else {
            // The race leaves the first writer's tip behind the record; bar 14 reads from a writer opened after it.
            let speed_engine = second_engine(&lane).await?;
            let speed_writer = speed_engine.open(&header, Clock::System).await?;
            report("bar 14 load", speed(&lane, &header, world.clone(), speed_writer.clone()).await, &mut failed)?;
            drop(speed_engine);
        }

        support::say!("probe: {failed} measured readings failed; a bar printed N/A gives its reason; the log holds each with its numbers");
        Ok(())
    })
}
