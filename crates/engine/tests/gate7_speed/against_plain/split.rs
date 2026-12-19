//! Where one act's time goes on the kind path, and why the engine's rate does not grow with callers (founder, 2026-11-19: "1.5X IS
//! THE MOTHERFUCKING LIMIT"). A timing harness over the public API only; the engine is not changed. It runs the sale of
//! `against_plain` through the engine, `ACTS` acts at 1 and at 8 callers on one wall, and prints for each:
//! the latency of an act (p50, p99, microseconds); the statements the database ran for it, read from `pg_stat_statements` (a
//! server started with `shared_preload_libraries=pg_stat_statements`): statements an act, the database's execution time an act,
//! commits (batches) and acts a commit, the biggest statements; the process's CPU time an act (`/proc/self/stat`), which is the
//! engine's and the callers' work with the database's waiting taken out; and the floors: an act answered from memory
//! (the same command sent again: the writer begins a transaction, reads the clock, commits, writes no row), the time to build and
//! sign a command, and the round trip of `SELECT 1` and of an empty transaction on one connection. Then the same acts by 8 callers on
//! 8 walls, one caller on each, each wall its own writer, to show whether one wall's writer is what caps the rate.
//! No assert macro (clippy.toml): the check returns `Result<(), String>`.

use super::{Engine, Measured, place, ratio, sale};
use super::super::{applied, shown};
use engine::outcome::Outcome;
use sqlx::Row;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Barrier;
use tokio::task::JoinHandle;

const ACTS: usize = 800;
const WALLS: usize = 8;

/// The micros of CPU the process has used, user and system together (`/proc/self/stat`, fields 14 and 15, 100 ticks a second).
fn cpu_micros() -> Result<u128, String> {
    let stat = std::fs::read_to_string("/proc/self/stat").map_err(shown)?;
    let after = stat.rsplit_once(')').ok_or_else(|| String::from("no stat"))?.1;
    let fields: Vec<&str> = after.split_whitespace().collect();
    let user: u128 = fields.get(11).ok_or_else(|| String::from("no utime"))?.parse().map_err(shown)?;
    let system: u128 = fields.get(12).ok_or_else(|| String::from("no stime"))?.parse().map_err(shown)?;
    user.checked_add(system).and_then(|ticks| ticks.checked_mul(10_000)).ok_or_else(|| String::from("cpu overflow"))
}

fn spread(mut each: Vec<Duration>) -> Result<(u128, u128), String> {
    each.sort_unstable();
    let at = |per_hundred: usize| -> Result<u128, String> {
        let place = each.len().checked_mul(per_hundred).and_then(|scaled| scaled.checked_div(100)).ok_or_else(|| String::from("no place"))?;
        each.get(place.min(each.len().saturating_sub(1))).map(Duration::as_micros).ok_or_else(|| String::from("nothing measured"))
    };
    Ok((at(50)?, at(99)?))
}

fn per(total: u128, acts: usize) -> Result<u128, String> {
    total.checked_div(u128::try_from(acts).map_err(shown)?).ok_or_else(|| String::from("no division"))
}

/// A count the database reported, as the unsigned number the ratios take.
fn unsigned(count: i64) -> Result<u128, String> {
    u128::try_from(count).map_err(shown)
}

/// The statements the server ran since the last reset, for the databases of the engine's walls.
async fn statements(admin: &sqlx::PgPool, acts: usize, label: &str) -> Result<(), String> {
    let rows = sqlx::query(
        "SELECT s.calls, round(s.total_exec_time * 1000)::bigint AS micros, s.rows, left(regexp_replace(s.query, '\\s+', ' ', 'g'), 150) AS query FROM pg_stat_statements s JOIN pg_database d ON d.oid = s.dbid WHERE d.datname LIKE 'speed_%' ORDER BY s.total_exec_time DESC",
    )
    .fetch_all(admin)
    .await
    .map_err(shown)?;
    let (mut calls, mut total_micros, mut commits, mut begins, mut selects, mut inserts) = (0_i64, 0_u128, 0_i64, 0_i64, 0_i64, 0_i64);
    for row in &rows {
        let query: String = row.try_get("query").map_err(shown)?;
        let each: i64 = row.try_get("calls").map_err(shown)?;
        let micros: i64 = row.try_get("micros").map_err(shown)?;
        calls = calls.saturating_add(each);
        total_micros = total_micros.saturating_add(unsigned(micros)?);
        let head = query.trim_start().to_ascii_uppercase();
        if head.starts_with("COMMIT") {
            commits = commits.saturating_add(each);
        } else if head.starts_with("BEGIN") {
            begins = begins.saturating_add(each);
        } else if head.starts_with("SELECT") {
            selects = selects.saturating_add(each);
        } else if head.starts_with("INSERT") {
            inserts = inserts.saturating_add(each);
        }
    }
    let acts_wide = u128::try_from(acts).map_err(shown)?;
    println!(
        "split: {label}: statements {calls} in all, {} an act (BEGIN {begins}, COMMIT {commits}, SELECT {selects}, INSERT {inserts}); database execution time {} us an act; acts a commit {}",
        ratio(unsigned(calls)?, acts_wide)?,
        per(total_micros, acts)?,
        ratio(acts_wide, unsigned(commits.max(1))?)?
    );
    for (at, row) in rows.iter().enumerate() {
        let query: String = row.try_get("query").map_err(shown)?;
        if at >= 14 && !query.trim_start().to_ascii_uppercase().starts_with("SELECT") {
            continue;
        }
        let each: i64 = row.try_get("calls").map_err(shown)?;
        let micros: i64 = row.try_get("micros").map_err(shown)?;
        let touched: i64 = row.try_get("rows").map_err(shown)?;
        println!("split: {label}: statement calls {each} ({} an act), {} us an act in the server, rows {touched}: {query}", ratio(unsigned(each)?, acts_wide)?, per(unsigned(micros)?, acts)?);
    }
    Ok(())
}

async fn reset(admin: &sqlx::PgPool) -> Result<(), String> {
    let _done = sqlx::query("SELECT pg_stat_statements_reset()").execute(admin).await.map_err(shown)?;
    Ok(())
}

/// `ACTS` sale commands sent once and then again by `callers` callers: p50, p99 and the total time of the second send, which the
/// writer answers from memory with no row.
async fn repeated(engine: &Engine, admin: &sqlx::PgPool, callers: usize) -> Result<(u128, u128, u128), String> {
    let each = ACTS.checked_div(callers).ok_or_else(|| String::from("no callers"))?;
    let mut sets = Vec::new();
    for caller in 0..callers {
        let buyer = engine.buyers.get(caller).copied().ok_or_else(|| String::from("no buyer"))?;
        let mut commands = Vec::with_capacity(each);
        for sold in 0..each {
            let item = engine.items.get(place(sold, callers, caller)?).copied().ok_or_else(|| String::from("no item"))?;
            let command = sale(&engine.world, item, buyer)?;
            applied(engine.writer.apply(command.clone()).await, "the first send")?;
            commands.push(command);
        }
        sets.push(commands);
    }
    reset(admin).await?;
    let gate = Arc::new(Barrier::new(callers));
    let began = Instant::now();
    let mut handles: Vec<JoinHandle<Result<Vec<Duration>, String>>> = Vec::new();
    for commands in sets {
        let (writer, gate) = (engine.writer.clone(), Arc::clone(&gate));
        handles.push(tokio::spawn(async move {
            let _leader = gate.wait().await;
            let mut latencies = Vec::with_capacity(commands.len());
            for command in commands {
                let one = Instant::now();
                match writer.apply(command).await {
                    Ok(Outcome::Applied(_) | Outcome::Repeated(_)) => {}
                    Ok(other) => return Err(format!("not the recorded outcome: {other:?}")),
                    Err(refusal) => return Err(format!("{refusal:?}")),
                }
                latencies.push(one.elapsed());
            }
            Ok(latencies)
        }));
    }
    let mut all = Vec::new();
    for handle in handles {
        all.extend(handle.await.map_err(shown)??);
    }
    let elapsed = began.elapsed().as_micros();
    let (p50, p99) = spread(all)?;
    statements(admin, ACTS, &format!("{callers} callers, the same commands sent again")).await?;
    Ok((p50, p99, elapsed))
}

/// The time to build and sign one sale command, the caller's own work before it sends.
fn signing(engine: &Engine) -> Result<(u128, u128), String> {
    let mut each = Vec::with_capacity(ACTS);
    let buyer = engine.buyers.first().copied().ok_or_else(|| String::from("no buyer"))?;
    for sold in 0..ACTS {
        let item = engine.items.get(place(sold, 1, 0)?).copied().ok_or_else(|| String::from("no item"))?;
        let one = Instant::now();
        let _command = sale(&engine.world, item, buyer)?;
        each.push(one.elapsed());
    }
    spread(each)
}

/// The round trip on one connection: `SELECT 1`, and an empty transaction (BEGIN and COMMIT).
async fn round_trips() -> Result<((u128, u128), (u128, u128)), String> {
    let named = std::env::var("DATABASE_URL").map_err(shown)?;
    let pool = PgPoolOptions::new().max_connections(1).connect(&named).await.map_err(shown)?;
    let (mut ones, mut empties) = (Vec::with_capacity(ACTS), Vec::with_capacity(ACTS));
    for _each in 0..ACTS {
        let one = Instant::now();
        let _row = sqlx::query("SELECT 1").fetch_one(&pool).await.map_err(shown)?;
        ones.push(one.elapsed());
    }
    let mut connection = pool.acquire().await.map_err(shown)?;
    for _each in 0..ACTS {
        let one = Instant::now();
        let transaction = sqlx::Connection::begin(&mut *connection).await.map_err(shown)?;
        transaction.commit().await.map_err(shown)?;
        empties.push(one.elapsed());
    }
    Ok((spread(ones)?, spread(empties)?))
}

#[test]
fn load_where_one_act_goes_and_why_callers_do_not_add_rate() -> Result<(), String> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(8).enable_all().build().map_err(shown)?;
    runtime.block_on(async {
        let named = std::env::var("DATABASE_URL").map_err(shown)?;
        let admin = PgPoolOptions::new().max_connections(2).connect(&named).await.map_err(shown)?;
        let _made = sqlx::query("CREATE EXTENSION IF NOT EXISTS pg_stat_statements").execute(&admin).await.map_err(shown)?;
        let engine = Engine::new().await?;
        let ((one_p50, one_p99), (empty_p50, empty_p99)) = round_trips().await?;
        println!("split: round trip on one connection: SELECT 1 p50 {one_p50} us p99 {one_p99} us; empty transaction (BEGIN, COMMIT) p50 {empty_p50} us p99 {empty_p99} us");
        let (sign_p50, sign_p99) = signing(&engine)?;
        println!("split: build and sign one sale command, the caller's own work: p50 {sign_p50} us, p99 {sign_p99} us");
        let mut rates = Vec::new();
        for callers in [1_usize, 8] {
            reset(&admin).await?;
            let cpu_before = cpu_micros()?;
            let side = engine.measured(callers).await?;
            let cpu = cpu_micros()?.saturating_sub(cpu_before);
            println!("split: {callers} callers, one wall: {}", side.line()?);
            println!("split: {callers} callers, one wall: process CPU {} us an act (engine and callers, the database not counted); wall time an act {} us", per(cpu, ACTS)?, per(side.elapsed.as_micros(), ACTS)?);
            statements(&admin, ACTS, &format!("{callers} callers, one wall")).await?;
            let (floor_p50, floor_p99, floor_elapsed) = repeated(&engine, &admin, callers).await?;
            println!("split: {callers} callers, one wall: an act answered from memory (a repeat: begin, clock read, commit, no row): p50 {floor_p50} us, p99 {floor_p99} us, {} us an act over all", per(floor_elapsed, ACTS)?);
            rates.push(side.elapsed.as_micros());
        }
        // The control: 8 callers, one on each of 8 walls (each wall its own database, writer and connections).
        let mut walls = vec![engine];
        while walls.len() < WALLS {
            walls.push(Engine::new().await?);
        }
        reset(&admin).await?;
        let each = ACTS.checked_div(WALLS).ok_or_else(|| String::from("no walls"))?;
        let gate = Arc::new(Barrier::new(WALLS));
        let cpu_before = cpu_micros()?;
        let began = Instant::now();
        let mut handles: Vec<JoinHandle<Result<Vec<Duration>, String>>> = Vec::new();
        for wall in &walls {
            let (writer, world, gate, items) = (wall.writer.clone(), Arc::clone(&wall.world), Arc::clone(&gate), Arc::clone(&wall.items));
            let buyer = wall.buyers.first().copied().ok_or_else(|| String::from("no buyer"))?;
            handles.push(tokio::spawn(async move {
                let _leader = gate.wait().await;
                let mut latencies = Vec::with_capacity(each);
                for sold in 0..each {
                    let item = items.get(place(sold, 1, 0)?).copied().ok_or_else(|| String::from("no item"))?;
                    let command = sale(&world, item, buyer)?;
                    let one = Instant::now();
                    applied(writer.apply(command).await, "a sale on its own wall")?;
                    latencies.push(one.elapsed());
                }
                Ok(latencies)
            }));
        }
        let mut latencies = Vec::new();
        for handle in handles {
            latencies.extend(handle.await.map_err(shown)??);
        }
        let side = Measured { elapsed: began.elapsed(), latencies };
        let cpu = cpu_micros()?.saturating_sub(cpu_before);
        println!("split: 8 callers, {WALLS} walls, one caller on each: {}", side.line()?);
        println!("split: 8 callers, {WALLS} walls: process CPU {} us an act", per(cpu, ACTS)?);
        statements(&admin, ACTS, "8 callers, 8 walls").await?;
        if let (Some(one), Some(eight)) = (rates.first(), rates.get(1)) {
            println!("split: time ratios: 1 caller to 8 callers on one wall {}, 1 caller to 8 walls {}", ratio(*one, *eight)?, ratio(*one, side.elapsed.as_micros())?);
        }
        Ok(())
    })
}
