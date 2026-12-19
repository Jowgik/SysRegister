//! Load (bar 14): 10 companies and 200,000 units, made through the writer as an import would, never by a bulk insert. Each wall
//! has one writer; the 10 writers run in parallel, one command waiting at a time for each. Reported: writes a second, p50 and
//! p99 of a write's latency (no process memory: the standard library reads none on every platform, founder, 2026-11-14: "drop
//! proc. make it platform agnostic"). R15's floor (design/rulings.md) is 500
//! writes a second per cell and a p99 of 50 ms; the check fails below it. The database is the cell's, `--cpus=2
//! --memory=1g` with `shared_buffers=256MB`, on disk. Run it in release: `cargo test --release --test bars load_`.
//! Then, for one whole company (core-rules.md bar 14): each list's milliseconds, read whole through the writer, first after the
//! import and again, in two rounds of reversed order, and once more after Postgres's own vacuum of the record's tables (read
//! from pg_stat_user_tables by sea-query, so no statement is written by hand, ban 13); and the cost of the design's own
//! operations on the company: `restore`, which reads the wall again and audits every row's tag and the seal, and `held`.
//! After the import each company moves value between its own units, one path a command, so holdings and paths are lists at
//! scale too; the company's wall is reopened by a second engine, timed, and once more after Postgres itself was restarted by
//! the box job (`LOAD_RESTART_DIR`), so its lists are read with Postgres's buffers empty. The operating system's file cache is
//! not emptied: that takes root on the box.
//! The warm rounds wait until Postgres's own vacuum and analyze have settled (`settled`), so the lists of one round are not read
//! beside Postgres's own work; the first round after the import is read while it runs.

use crate::common::{Mounting as _, World, count, lane_of, ok, run, shown};
use crate::common::{rows, triggers};
use crate::common::{recorded, unsigned};
use base::id::Uuid;
use std::sync::Arc;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use record::fact::FactRow;
use record::start::Start;
use record::state::VersionRow;
use record::value::HoldingRow;
use sea_query::{Alias, Expr, ExprTrait, PostgresQueryBuilder, Query};
use sea_query::{Asterisk, Func};
use sqlx::{Connection, Row};
use sqlx::postgres::PgConnection;
use store::record::start::StartColumn;
use std::time::{Duration, Instant};
use tokio::task::JoinHandle;
use transaction::Header;

const COMPANIES: usize = 10;
/// A wall's units: 20,000, of which the founding act starts the first (lane.found with world.boot), so the import starts the rest.
const UNITS_PER_COMPANY: usize = 20_000;
const IMPORT_STARTS_PER_COMPANY: usize = UNITS_PER_COMPANY - 1;
const FLOOR_WRITES_A_SECOND: u128 = 500;
const FLOOR_P99_MILLIS: u128 = 50;
/// Paths each company makes after its import: unit 2k gives one minor to unit 2k+1, every unit may owe and hold.
const PATHS_PER_COMPANY: usize = 10_000;
/// How long the test waits for the box job to restart Postgres.
const RESTART_DEADLINE: Duration = Duration::from_secs(300);

fn percentile(sorted: &[Duration], per_thousand: usize) -> Result<Duration, String> {
    let last = sorted.len().saturating_sub(1);
    let at = sorted.len().saturating_mul(per_thousand).checked_div(1_000).ok_or_else(|| String::from("no division"))?.min(last);
    sorted.get(at).copied().ok_or_else(|| String::from("no latency measured"))
}

fn import(world: World, writer: Writer) -> JoinHandle<Result<Vec<Duration>, String>> {
    tokio::spawn(async move {
        let mut latencies = Vec::with_capacity(IMPORT_STARTS_PER_COMPANY);
        for _unit in 0..IMPORT_STARTS_PER_COMPANY {
            let command = world.start(World::sides(true, true))?.0;
            let began = Instant::now();
            ok(writer.apply(command).await, "a start of the import")?;
            latencies.push(began.elapsed());
        }
        Ok(latencies)
    })
}

/// Value moved between the company's own units, `PATHS_PER_COMPANY` paths, each a command of its own, and each one's latency.
fn paths(world: World, writer: Writer, units: Vec<Uuid>) -> JoinHandle<Result<Vec<Duration>, String>> {
    tokio::spawn(async move {
        let mut latencies = Vec::with_capacity(PATHS_PER_COMPANY);
        // The founding act's first agent holds no value and takes no path (its kind's sides are closed), so it is never an end of one.
        let agent = world.agent;
        let units: Vec<Uuid> = units.into_iter().filter(|unit| *unit != agent).collect();
        for pair in units.windows(2).take(PATHS_PER_COMPANY) {
            let [from, to] = pair else { continue };
            let command = world.command("moves value", vec![world.path(1, *from, *to)?])?;
            let began = Instant::now();
            ok(writer.apply(command).await, "a path after the import")?;
            latencies.push(began.elapsed());
        }
        if latencies.len() == PATHS_PER_COMPANY {
            Ok(latencies)
        } else {
            Err(format!("{} paths made, not {PATHS_PER_COMPANY}", latencies.len()))
        }
    })
}

/// Waits for the box job to restart Postgres: the test writes `ready` in `LOAD_RESTART_DIR` and the job writes `restarted`
/// there once Postgres answers again; how long that took.
async fn restarted() -> Result<Duration, String> {
    let dir = std::env::var("LOAD_RESTART_DIR")
        .map_err(|absent| format!("LOAD_RESTART_DIR: {absent}: bar 14's cold read needs the box job that restarts Postgres"))?;
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).map_err(shown)?;
    std::fs::write(dir.join("ready"), b"ready").map_err(shown)?;
    let began = Instant::now();
    while !dir.join("restarted").exists() {
        if began.elapsed() > RESTART_DEADLINE {
            return Err(format!("Postgres was not restarted within {RESTART_DEADLINE:?}"));
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    Ok(began.elapsed())
}

/// How long Postgres's own vacuum may take to reach every table the import filled: autovacuum wakes each minute
/// (autovacuum_naptime) and an insert-only table is vacuumed once 1,000 rows and a fifth of it were inserted.
const VACUUM_DEADLINE: Duration = Duration::from_secs(600);
/// A table is waited for once the import inserted this many rows into it (autovacuum_vacuum_insert_threshold).
const VACUUM_INSERTS: i64 = 1_000;
/// How long the load waits for a checkpoint of Postgres's own to complete.
const CHECKPOINT_DEADLINE: Duration = Duration::from_secs(900);

/// The lists of one company, each read whole through the writer.
#[derive(Debug, Clone)]
enum List {
    Units,
    Versions,
    Facts,
    Holdings,
    Triggers,
    Transactions,
    Paths,
}

const LISTS: [List; 7] = [List::Units, List::Versions, List::Facts, List::Holdings, List::Triggers, List::Transactions, List::Paths];

/// The rows of `list` of the company `by` writes, read whole.
async fn read(walls: &Walls, by: &Writer, list: List) -> Result<usize, String> {
    Ok(match list {
        List::Units => rows::<Start<base::mark::Read>>(walls, by, StartColumn::Table).await?.len(),
        List::Versions => rows::<VersionRow<base::mark::Read>>(walls, by, store::record::state::VersionColumn::Table).await?.len(),
        List::Facts => rows::<FactRow<base::mark::Read>>(walls, by, store::record::fact::FactColumn::Table).await?.len(),
        List::Holdings => rows::<HoldingRow<base::mark::Read>>(walls, by, store::record::value::HoldingColumn::Table).await?.len(),
        List::Triggers => triggers(walls, by).await?.len(),
        List::Transactions => rows::<Header<engine::cause::Cause, base::mark::Read>>(walls, by, store::transaction::Column::Table).await?.len(),
        List::Paths => rows::<transaction::path::Row<base::mark::Read>>(walls, by, store::transaction::path::Column::Table).await?.len(),
    })
}

/// Each list of `lists` read whole, in that order, its rows and milliseconds printed under `phase`.
async fn timed(walls: &Walls, by: &Writer, lists: &[List], phase: &str) -> Result<(), String> {
    for list in lists {
        let began = Instant::now();
        let held = read(walls, by, list.clone()).await?;
        println!("load list: {phase} {list:?} rows {held} ms {}", began.elapsed().as_millis());
    }
    Ok(())
}

/// The tables of the database at `url` the import inserted `VACUUM_INSERTS` rows or more into, each with whether Postgres has
/// vacuumed it since, read from pg_stat_user_tables.
async fn vacuum_state(url: &str) -> Result<Vec<(String, bool)>, String> {
    let (sql, _values) = Query::select()
        .column(Alias::new("relname"))
        .column(Alias::new("n_tup_ins"))
        .expr(Expr::col(Alias::new("last_autovacuum")).is_not_null())
        .from(Alias::new("pg_stat_user_tables"))
        .build(PostgresQueryBuilder);
    let mut connection = PgConnection::connect(url).await.map_err(shown)?;
    let found = sqlx::query(&sql).fetch_all(&mut connection).await.map_err(shown)?;
    let mut tables = Vec::new();
    for row in &found {
        let inserted = row.try_get::<i64, usize>(1).map_err(shown)?;
        if inserted >= VACUUM_INSERTS {
            tables.push((row.try_get::<String, usize>(0).map_err(shown)?, row.try_get::<bool, usize>(2).map_err(shown)?));
        }
    }
    Ok(tables)
}

/// Waits until Postgres's own vacuum has run on every table the import filled, and how long that took; past
/// `VACUUM_DEADLINE`, the tables not yet vacuumed are the failure.
async fn vacuumed(url: &str) -> Result<Duration, String> {
    let began = Instant::now();
    loop {
        let waiting: Vec<String> = vacuum_state(url).await?.into_iter().filter(|(_table, done)| !done).map(|(table, _done)| table).collect();
        if waiting.is_empty() {
            return Ok(began.elapsed());
        }
        if began.elapsed() > VACUUM_DEADLINE {
            return Err(format!("no vacuum within {VACUUM_DEADLINE:?} of the tables {waiting:?}"));
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}

/// How long autovacuum sleeps between its rounds, read from pg_settings (autovacuum_naptime, in seconds).
async fn naptime(url: &str) -> Result<Duration, String> {
    let (sql, _values) = Query::select().column(Alias::new("name")).column(Alias::new("setting")).from(Alias::new("pg_settings")).build(PostgresQueryBuilder);
    let mut connection = PgConnection::connect(url).await.map_err(shown)?;
    let found = sqlx::query(&sql).fetch_all(&mut connection).await.map_err(shown)?;
    for row in &found {
        if row.try_get::<String, usize>(0).map_err(shown)? == "autovacuum_naptime" {
            let seconds = row.try_get::<String, usize>(1).map_err(shown)?.parse::<u64>().map_err(shown)?;
            return Ok(Duration::from_secs(seconds));
        }
    }
    Err(String::from("pg_settings has no autovacuum_naptime"))
}

/// How many vacuums and analyzes Postgres is running now (pg_stat_progress_vacuum and pg_stat_progress_analyze).
async fn working(url: &str) -> Result<i64, String> {
    let mut connection = PgConnection::connect(url).await.map_err(shown)?;
    let mut running = 0_i64;
    for view in ["pg_stat_progress_vacuum", "pg_stat_progress_analyze"] {
        let (sql, _values) = Query::select().expr(Func::count(Expr::col(Asterisk))).from(Alias::new(view)).build(PostgresQueryBuilder);
        let now: i64 = sqlx::query_scalar(&sql).fetch_one(&mut connection).await.map_err(shown)?;
        running = running.checked_add(now).ok_or_else(|| String::from("a count past i64"))?;
    }
    Ok(running)
}

/// The blocks Postgres's client backends wrote themselves since its statistics began (pg_stat_io, backend_type "client
/// backend"): a read that has to evict a changed page writes it first, and is slowed by that write.
async fn backend_writes(url: &str) -> Result<i64, String> {
    let (sql, _values) = Query::select().column(Alias::new("backend_type")).column(Alias::new("writes")).from(Alias::new("pg_stat_io")).build(PostgresQueryBuilder);
    let mut connection = PgConnection::connect(url).await.map_err(shown)?;
    let found = sqlx::query(&sql).fetch_all(&mut connection).await.map_err(shown)?;
    let mut written = 0_i64;
    for row in &found {
        if row.try_get::<String, usize>(0).map_err(shown)? == "client backend" {
            // NULL: the row's object and context take no write (pg_stat_io), so it adds nothing.
            if let Some(writes) = row.try_get::<Option<i64>, usize>(1).map_err(shown)? {
                written = written.checked_add(writes).ok_or_else(|| String::from("a count past i64"))?;
            }
        }
    }
    Ok(written)
}

/// The checkpoints Postgres has begun, timed and requested (pg_stat_checkpointer).
async fn checkpoints(url: &str) -> Result<i64, String> {
    let (sql, _values) = Query::select().column(Alias::new("num_timed")).column(Alias::new("num_requested")).from(Alias::new("pg_stat_checkpointer")).build(PostgresQueryBuilder);
    let mut connection = PgConnection::connect(url).await.map_err(shown)?;
    let row = sqlx::query(&sql).fetch_one(&mut connection).await.map_err(shown)?;
    row.try_get::<i64, usize>(0).map_err(shown)?.checked_add(row.try_get::<i64, usize>(1).map_err(shown)?).ok_or_else(|| String::from("a count past i64"))
}

/// Waits until a checkpoint of Postgres's own has completed since now: one begins after the one running now has ended, so two
/// more begun means the first has written every page changed before it; how long that took. Past `CHECKPOINT_DEADLINE`, three
/// of Postgres's default checkpoint_timeout (300 s), the missing checkpoint is the failure.
async fn checkpointed(url: &str) -> Result<Duration, String> {
    let began = Instant::now();
    let deadline = CHECKPOINT_DEADLINE;
    let at = checkpoints(url).await?;
    let want = at.checked_add(2).ok_or_else(|| String::from("a count past i64"))?;
    while checkpoints(url).await? < want {
        if began.elapsed() > deadline {
            return Err(format!("no completed checkpoint within {deadline:?}"));
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
    Ok(began.elapsed())
}

/// Waits until Postgres's own vacuum has settled: every table the import filled vacuumed, and no vacuum or analyze running
/// for two of autovacuum's naps in a row, so the reads after it do not share the cell with Postgres's own work; how long that
/// took. Past `VACUUM_DEADLINE` the tables or the work still going are the failure.
async fn settled(url: &str) -> Result<Duration, String> {
    let began = Instant::now();
    let quiet_for = naptime(url).await?.checked_mul(2).ok_or_else(|| String::from("a nap past Duration"))?;
    let mut quiet_since = Instant::now();
    loop {
        let waiting: Vec<String> = vacuum_state(url).await?.into_iter().filter(|(_table, done)| !done).map(|(table, _done)| table).collect();
        let running = working(url).await?;
        if !waiting.is_empty() || running > 0 {
            quiet_since = Instant::now();
        } else if quiet_since.elapsed() >= quiet_for {
            return Ok(began.elapsed());
        }
        if began.elapsed() > VACUUM_DEADLINE {
            return Err(format!("Postgres's vacuum did not settle within {VACUUM_DEADLINE:?}: tables {waiting:?}, {running} running"));
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

#[test]
fn load_ten_companies_and_two_hundred_thousand_units_through_the_writers() -> Result<(), String> {
    run(async {
        let worlds: Vec<World> = (0..COMPANIES).map(|_n| World::mounting()).collect();
        let lane = lane_of(24).await?;
        let mut handles = Vec::new();
        let mut writers = Vec::new();
        let mut founded: Vec<World> = Vec::new();
        for founding in &worlds {
            let mut world = founding.clone();
            let writer = lane.found(&mut world, Clock::System).await?;
            world.boot(&writer).await?;
            founded.push(world.clone());
            handles.push(import(world, writer.clone()));
            writers.push(writer);
        }
        let began = Instant::now();
        let mut latencies: Vec<Duration> = Vec::new();
        for handle in handles {
            latencies.extend(handle.await.map_err(shown)??);
        }
        let elapsed = began.elapsed();
        latencies.sort();
        let writes = u128::try_from(latencies.len()).map_err(shown)?;
        let millis = elapsed.as_millis().max(1);
        let rate = writes.checked_mul(1_000).and_then(|scaled| scaled.checked_div(millis)).ok_or_else(|| String::from("a rate past 128 bits"))?;
        let p50 = percentile(&latencies, 500)?;
        let p99 = percentile(&latencies, 990)?;
        let slowest = latencies.last().copied().ok_or_else(|| String::from("no latency measured"))?;
        println!(
            "load: companies {COMPANIES} units {writes} elapsed_ms {millis} writes_per_s {rate} p50_us {} p99_us {} max_us {}",
            p50.as_micros(),
            p99.as_micros(),
            slowest.as_micros()
        );
        let began = Instant::now();
        let mut moving = Vec::new();
        for (world, writer) in founded.iter().zip(&writers) {
            let units: Vec<Uuid> = rows::<Start<base::mark::Read>>(&lane.walls, writer, StartColumn::Table).await?.iter().map(Start::unit).collect();
            moving.push(paths(world.clone(), writer.clone(), units));
        }
        let mut path_latencies: Vec<Duration> = Vec::new();
        for handle in moving {
            path_latencies.extend(handle.await.map_err(shown)??);
        }
        let path_ms = began.elapsed().as_millis().max(1);
        path_latencies.sort();
        let path_writes = u128::try_from(path_latencies.len()).map_err(shown)?;
        println!(
            "load paths: companies {COMPANIES} paths {path_writes} elapsed_ms {path_ms} writes_per_s {} p50_us {} p99_us {}",
            path_writes.checked_mul(1_000).and_then(|scaled| scaled.checked_div(path_ms)).ok_or_else(|| String::from("a rate past 128 bits"))?,
            percentile(&path_latencies, 500)?.as_micros(),
            percentile(&path_latencies, 990)?.as_micros()
        );
        let company = writers.first().ok_or_else(|| String::from("no company"))?;
        let mut reversed = LISTS;
        reversed.reverse();
        timed(&lane.walls, company, &LISTS, "first-after-import round-1").await?;
        let quiet = settled(&lane.url).await?;
        println!("load vacuum: Postgres's own vacuum and analyze settled after {} ms", quiet.as_millis());
        let written = backend_writes(&lane.url).await?;
        timed(&lane.walls, company, &reversed, "warm round-2-reversed").await?;
        let after_round_two = backend_writes(&lane.url).await?;
        println!("load io: warm round-2-reversed client backends wrote {} blocks", after_round_two.saturating_sub(written));
        timed(&lane.walls, company, &LISTS, "warm round-3").await?;
        println!("load io: warm round-3 client backends wrote {} blocks", backend_writes(&lane.url).await?.saturating_sub(after_round_two));
        let waited = vacuumed(&lane.url).await?;
        println!("load vacuum: every filled table vacuumed by Postgres after {} ms", waited.as_millis());
        timed(&lane.walls, company, &reversed, "after-vacuum round-1-reversed").await?;
        timed(&lane.walls, company, &LISTS, "after-vacuum round-2").await?;
        let checkpoint = checkpointed(&lane.url).await?;
        println!("load checkpoint: a checkpoint of Postgres's own completed after {} ms", checkpoint.as_millis());
        let written = backend_writes(&lane.url).await?;
        timed(&lane.walls, company, &LISTS, "after-checkpoint round-1").await?;
        let after_checkpoint_one = backend_writes(&lane.url).await?;
        println!("load io: after-checkpoint round-1 client backends wrote {} blocks", after_checkpoint_one.saturating_sub(written));
        timed(&lane.walls, company, &reversed, "after-checkpoint round-2-reversed").await?;
        println!(
            "load io: after-checkpoint round-2-reversed client backends wrote {} blocks",
            backend_writes(&lane.url).await?.saturating_sub(after_checkpoint_one)
        );
        for round in ["round-1", "round-2"] {
            let began = Instant::now();
            let restored = company.restore().await.map_err(shown)?;
            let restore_ms = began.elapsed().as_millis();
            let began = Instant::now();
            let held_out = company.held().await.map_err(shown)?;
            println!(
                "load operation: {round} restore ms {restore_ms} held-out {} | held ms {} held-out {}",
                restored.len(),
                began.elapsed().as_millis(),
                held_out.len()
            );
        }
        let mut held = 0_i64;
        for writer in &writers {
            held += count(&lane.walls, writer, StartColumn::Table).await?;
        }
        let header = recorded(&lane.walls, company).await?;
        let service: Arc<dyn engine::keys::KeyService> = lane.keys.clone();
        let began = Instant::now();
        let second = Walls::connect(&lane.url, 4, Arc::clone(&service), unsigned()).await.map_err(shown)?;
        let reopened = second.open(&header, Clock::System).await.map_err(shown)?;
        println!("load operation: reopen of the company by a second engine ms {}", began.elapsed().as_millis());
        timed(&second, &reopened, &LISTS, "after-reopen round-1").await?;
        let waited = restarted().await?;
        let began = Instant::now();
        let third = Walls::connect(&lane.url, 4, service, unsigned()).await.map_err(shown)?;
        let cold = third.open(&header, Clock::System).await.map_err(shown)?;
        println!(
            "load operation: reopen after a Postgres restart ms {} (the restart took {} ms)",
            began.elapsed().as_millis(),
            waited.as_millis()
        );
        timed(&third, &cold, &LISTS, "cold-after-postgres-restart round-1").await?;
        timed(&third, &cold, &reversed, "after-postgres-restart round-2-reversed").await?;
        if held != 200_000 {
            return Err(format!("{held} units are held, not 200000 (the starts: a declaration of an attribute or a measure is no unit)"));
        }
        if rate < FLOOR_WRITES_A_SECOND {
            return Err(format!("{rate} writes a second is under R15's floor of {FLOOR_WRITES_A_SECOND}"));
        }
        if p99.as_micros() > FLOOR_P99_MILLIS.saturating_mul(1_000) {
            return Err(format!("a p99 of {} microseconds is over R15's floor of {FLOOR_P99_MILLIS} ms", p99.as_micros()));
        }
        Ok(())
    })
}
