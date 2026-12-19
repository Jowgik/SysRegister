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
use fixture::outcome::{run, shown};
use fixture::shared::STOCK;
use fixture::world::World;
use seal::publish::Publication;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use store::record::start::StartColumn;
use store::record::state::VersionColumn;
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
fn plus(held: usize, more: usize) -> Result<usize, String> {
    held.checked_add(more).ok_or_else(|| String::from("a count past usize"))
}

/// Print a reading as passed or failed, and count its failure.
fn report(name: &str, reading: Result<String, String>, failed: &mut usize) {
    match reading {
        Ok(line) => println!("reading {name}: PASS {line}"),
        Err(why) => {
            *failed = failed.saturating_add(1);
            println!("reading {name}: FAILED {why}");
        }
    }
}

/// A hash as its 64 hex characters.
fn hex32(bytes: [u8; 32]) -> String {
    bytes.iter().fold(String::with_capacity(64), |mut text, byte| {
        text.push_str(&format!("{byte:02x}"));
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
async fn counts(lane: &Lane, writer: &Writer) -> Result<Counts, String> {
    Ok(Counts {
        starts: count(&lane.walls, writer, StartColumn::Table).await?,
        versions: count(&lane.walls, writer, VersionColumn::Table).await?,
        transactions: count(&lane.walls, writer, store::transaction::Column::Table).await?,
        triggers: count(&lane.walls, writer, store::trigger::Column::Table).await?,
        blocks: count(&lane.walls, writer, BlockColumn::Table).await?,
    })
}

/// `label` grew from `was` to `now`, by exactly `want`; or why not.
fn grew(label: &str, was: i64, now: i64, want: i64) -> Result<(), String> {
    let grown = now.checked_sub(was).ok_or_else(|| format!("{label} went down from {was} to {now}"))?;
    if grown == want { Ok(()) } else { Err(format!("{label} grew by {grown}, not the {want} acts applied")) }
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
    others: Vec<String>,
    before: Counts,
    after: Counts,
    seen: Seen,
}

/// One engine over the wall's database, holding the same wall keys as the first engine: a second writer cannot be refused by
/// the first process, which is what lets several writers hold one wall at once (attack/race.rs).
async fn second_engine(lane: &Lane) -> Result<Walls, String> {
    connect(&lane.url, 16, Arc::clone(&lane.keys)).await
}

/// Bar 8: a second writer for the open wall on the same engine is refused `WallAlreadyOpen`.
async fn same_engine_refused(walls: &Walls, header: &Header<Cause, base::mark::Read>) -> Result<String, String> {
    match walls.open(header, Clock::System).await {
        Err(Refusal::WallAlreadyOpen) => Ok(String::from("the second writer on the same engine is refused WallAlreadyOpen; the one writer is ordered")),
        Ok(_started) => Err(String::from("a second writer was started for a wall already open")),
        Err(other) => Err(format!("the second writer was refused {other:?}, not WallAlreadyOpen")),
    }
}

/// A reader's turns: the blocks first, then the versions and their transactions, so a version whose transaction is missing is a
/// row seen before its commit; the blocks' numbers must always be a prefix of the chain.
async fn poll(walls: Arc<Walls>, writer: Writer, done: Arc<AtomicBool>) -> Result<Seen, String> {
    let mut seen = Seen { worst_unpaired: 0, gaps: 0, reads: 0 };
    while !done.load(Ordering::SeqCst) {
        let blocks: Vec<BlockRow<base::mark::Read>> = rows(&walls, &writer, BlockColumn::Table).await?;
        let versions: Vec<record::state::VersionRow<base::mark::Read>> = rows(&walls, &writer, VersionColumn::Table).await?;
        let headers: Vec<Header<Cause, base::mark::Read>> = rows(&walls, &writer, store::transaction::Column::Table).await?;
        let sequences: BTreeSet<i64> = blocks.iter().map(BlockRow::sequence).collect();
        if let Some(most) = sequences.iter().next_back().copied() {
            let held = i64::try_from(sequences.len()).map_err(shown)?;
            if held != most {
                seen.gaps = plus(seen.gaps, 1)?;
            }
        }
        let known: BTreeSet<Uuid> = headers.iter().map(|header| header.id()).collect();
        let unpaired = versions.iter().filter(|version| !known.contains(&version.tx())).count();
        seen.worst_unpaired = seen.worst_unpaired.max(unpaired);
        seen.reads = plus(seen.reads, 1)?;
    }
    Ok(seen)
}

/// The race: several engines' writers on the one wall, `ROUNDS` times, each writer's ask behind a barrier; readers poll all the
/// while. Returns what each ask got and how the record grew.
async fn exercise(world: &World, lane: &Lane, first: Writer, header: &Header<Cause, base::mark::Read>) -> Result<Raced, String> {
    // One engine cannot hold two writers of a wall, so every other writer comes from an engine of its own over the same
    // database and keys. The engines stay alive for the whole race.
    let mut engines: Vec<Walls> = Vec::new();
    let mut writers: Vec<Writer> = vec![first.clone()];
    for _extra in 1..WRITERS {
        let engine = second_engine(lane).await?;
        let writer = engine.open(header, Clock::System).await.map_err(shown)?;
        engines.push(engine);
        writers.push(writer);
    }
    let before = counts(lane, &first).await?;
    let done = Arc::new(AtomicBool::new(false));
    let readers: Vec<JoinHandle<Result<Seen, String>>> = (0..READERS)
        .map(|_reader| tokio::spawn(poll(Arc::clone(&lane.walls), first.clone(), Arc::clone(&done))))
        .collect();
    let mut applied = 0_usize;
    let mut conflicts = 0_usize;
    let mut others: Vec<String> = Vec::new();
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
            let answer = handle.await.map_err(shown)?;
            match answer {
                Ok(Outcome::Applied(_)) => applied = plus(applied, 1)?,
                Err(Refusal::UniqueViolation(_)) => conflicts = plus(conflicts, 1)?,
                other => others.push(format!("round {round}: {other:?}")),
            }
        }
    }
    done.store(true, Ordering::SeqCst);
    let mut seen = Seen { worst_unpaired: 0, gaps: 0, reads: 0 };
    for reader in readers {
        let held = reader.await.map_err(shown)??;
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
    fn concurrency(&self) -> Result<String, String> {
        let asks = self.writers.checked_mul(self.rounds).ok_or_else(|| String::from("a count past usize"))?;
        let answered = self.applied.checked_add(self.conflicts).and_then(|some| some.checked_add(self.others.len())).ok_or_else(|| String::from("a count past usize"))?;
        if answered != asks {
            return Err(format!("{answered} answers for {asks} asks"));
        }
        if !self.others.is_empty() {
            return Err(format!("{} asks got neither an applied act nor the key's refusal: {}", self.others.len(), self.others.join("; ")));
        }
        if self.conflicts == 0 {
            return Err(format!("{} writers never met the key on (wall, sequence): the race did not happen", self.writers));
        }
        let applied = i64::try_from(self.applied).map_err(shown)?;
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
fn no_uncommitted(raced: &Raced) -> Result<String, String> {
    if raced.seen.reads == 0 {
        return Err(String::from("no reader ran while the writers ran"));
    }
    if raced.seen.worst_unpaired == 0 && raced.seen.gaps == 0 {
        Ok(format!("{} reads during the rounds saw 0 versions before their transaction and 0 chain gaps", raced.seen.reads))
    } else {
        Err(format!(
            "a reader saw {} versions before their commit and {} chain gaps in {} reads",
            raced.seen.worst_unpaired, raced.seen.gaps, raced.seen.reads
        ))
    }
}

/// Bar 2: the blocks are a total order with no gap, the record rebuilds the last block's root, the seal verifies, and the
/// record replayed in commit order on a second database gives 0 findings.
async fn deterministic(lane: &Lane, writer: &Writer) -> Result<String, String> {
    let record = Record::read(&lane.walls, writer).await.map_err(shown)?;
    let (recovery, findings) = record.recover().map_err(shown)?;
    let mut blocks: Vec<BlockRow<base::mark::Read>> = rows(&lane.walls, writer, BlockColumn::Table).await?;
    blocks.sort_by_key(BlockRow::sequence);
    let last = blocks.last().ok_or_else(|| String::from("the wall has no block"))?;
    let mut sequences: Vec<i64> = blocks.iter().map(BlockRow::sequence).collect();
    sequences.sort_unstable();
    let want: Vec<i64> = (1..=i64::try_from(sequences.len()).map_err(shown)?).collect();
    if sequences != want {
        return Err(format!("the blocks are numbered {sequences:?}, not 1 to {} with no gap or fork", sequences.len()));
    }
    if last.wall_root() != recovery.root() {
        return Err(format!("the last block holds root {}, the record rebuilds to {}", hex32(last.wall_root()), hex32(recovery.root())));
    }
    if !findings.is_empty() {
        return Err(format!("the record's own rebuild found {:?}", findings));
    }
    let sealed = lane.walls.verify(writer, &Publication::Nothing).await.map_err(shown)?;
    if !sealed.findings().is_empty() {
        return Err(format!("the seal verified {} blocks and found {:?}", sealed.blocks(), sealed.findings()));
    }
    let rerun = lane.sharing().await?;
    let replay = record.check(&rerun.walls).await.map_err(shown)?;
    if !replay.is_empty() {
        return Err(format!("the replay on a second database gave {} findings: {:?}", replay.len(), replay));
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
    fn percentile(&self, per_hundred: usize) -> Result<u128, String> {
        let mut sorted: Vec<Duration> = self.latencies.clone();
        sorted.sort_unstable();
        let place = sorted.len().checked_mul(per_hundred).and_then(|scaled| scaled.checked_div(100)).ok_or_else(|| String::from("a place past usize"))?;
        let place = place.min(sorted.len().saturating_sub(1));
        sorted.get(place).map(Duration::as_micros).ok_or_else(|| String::from("no latency measured"))
    }

    fn line(&self, side: &str) -> Result<String, String> {
        let per_second = u128::try_from(self.sales).map_err(shown)?.checked_mul(1_000_000).and_then(|scaled| scaled.checked_div(self.elapsed.as_micros().max(1))).ok_or_else(|| String::from("a rate past u128"))?;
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
async fn speed(lane: &Lane, header: &Header<Cause, base::mark::Read>, world: World, setup: Writer) -> Result<String, String> {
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
        let writer = engine.open(header, Clock::System).await.map_err(shown)?;
        engines.push(engine);
        writers.push(writer);
    }
    let items = Arc::new(items);
    let gate = Arc::new(Barrier::new(WRITERS));
    let started = Instant::now();
    let mut handles: Vec<JoinHandle<Result<Sales, String>>> = Vec::new();
    for (writer_place, writer) in writers.into_iter().enumerate() {
        let (world, gate, items) = (world.clone(), Arc::clone(&gate), Arc::clone(&items));
        let buyer = buyers.get(writer_place).copied().ok_or_else(|| String::from("no buyer"))?;
        handles.push(tokio::spawn(async move {
            let _turn = gate.wait().await;
            let mut latencies = Vec::with_capacity(SALES_PER_WRITER);
            let mut conflicts = 0_usize;
            for sale in 0..SALES_PER_WRITER {
                let place = sale.checked_mul(WRITERS).and_then(|scaled| scaled.checked_add(writer_place)).and_then(|at| at.checked_rem(ITEMS)).ok_or_else(|| String::from("a place past usize"))?;
                let item = items.get(place).copied().ok_or_else(|| String::from("no item"))?;
                let began = Instant::now();
                let mut tries = 0_usize;
                loop {
                    tries = plus(tries, 1)?;
                    if tries > TRIES {
                        return Err(format!("a sale lost the (wall, sequence) key {tries} times"));
                    }
                    let command = world.command("a sale", vec![world.path(1, item, buyer)?])?;
                    match writer.apply(command).await {
                        Ok(Outcome::Applied(_)) => {
                            latencies.push(began.elapsed());
                            break;
                        }
                        Err(Refusal::UniqueViolation(_)) => conflicts = plus(conflicts, 1)?,
                        other => return Err(format!("a sale through the engine was not applied: {other:?}")),
                    }
                }
            }
            Ok(Sales { times: latencies, retried: conflicts })
        }));
    }
    let mut measured = Measured { sales: 0, elapsed: Duration::ZERO, latencies: Vec::new() };
    let mut conflicts = 0_usize;
    for handle in handles {
        let sales = handle.await.map_err(shown)??;
        measured.latencies.extend(sales.times);
        conflicts = plus(conflicts, sales.retried)?;
    }
    measured.elapsed = started.elapsed();
    measured.sales = measured.latencies.len();
    drop(engines);
    let line = measured.line("through the multi-writer shape")?;
    let per_second = u128::try_from(measured.sales).map_err(shown)?.checked_mul(1_000_000).and_then(|scaled| scaled.checked_div(measured.elapsed.as_micros().max(1))).ok_or_else(|| String::from("a rate past u128"))?;
    let p99 = measured.percentile(99)?;
    if per_second < FLOOR_WRITES_A_SECOND {
        return Err(format!("{line}: {per_second} writes a second is under R15's floor of {FLOOR_WRITES_A_SECOND}"));
    }
    if p99 > FLOOR_P99_MICROS {
        return Err(format!("{line}: p99 {p99} us is over R15's floor of {FLOOR_P99_MICROS} us"));
    }
    Ok(format!("{line}, {conflicts} sales retried on the (wall, sequence) key; the plain side is the same box's speed_plain bar, kept beside this log"))
}

#[test]
fn probe_the_multi_writer_shape_on_five_bars() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (lane, first) = one(&mut world).await?;
        let lane = Arc::new(lane);
        let header = recorded(&lane.walls, &first).await?;
        let mut failed = 0_usize;

        report("bar 8 second writer on one engine", same_engine_refused(&lane.walls, &header).await, &mut failed);
        let raced = exercise(&world, &lane, first.clone(), &header).await?;
        report("bar 9 concurrency", raced.concurrency(), &mut failed);
        report("bar 8 isolation", no_uncommitted(&raced), &mut failed);
        report("bar 2 determinism", deterministic(&lane, &first).await, &mut failed);
        println!("reading bar 11 compile proof: N/A the multi-writer shape adds no type, so the compiler has no new wrong state to refuse; the shipped one-writer types' proof is tests/compile-proof, run by the build");
        if cfg!(debug_assertions) {
            println!("reading bar 14 load: N/A the load bars are a release measurement (scripts/box/load.env); run `cargo test --release --test multi_writer_probe -- --nocapture`");
        } else {
            // The race leaves the first writer's tip behind the record; bar 14 reads from a writer opened after it.
            let speed_engine = second_engine(&lane).await?;
            let speed_writer = speed_engine.open(&header, Clock::System).await.map_err(shown)?;
            report("bar 14 load", speed(&lane, &header, world.clone(), speed_writer.clone()).await, &mut failed);
            drop(speed_engine);
        }

        println!("probe: {failed} measured readings failed; a bar printed N/A gives its reason; the log holds each with its numbers");
        Ok(())
    })
}
