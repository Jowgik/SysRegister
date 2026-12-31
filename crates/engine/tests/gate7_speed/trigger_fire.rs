//! The cost of a scheduled fire, written plain against the same fire through `Writer::due` (founder-rulings.md, 2026-11-23:
//! "ok. do b."). A wall founded on `trigger_kind/scheduled.rs`'s fixture holds `count` orders, each worth a number and stating a
//! due time already past; the kind "lapse" fires at the time each states. Plain: one database transaction inserting one receipt
//! row per due order, built by sea-query's typed builders. Engine: the writer's own look at its clock (`Writer::due`), one act of
//! the wall's automation agent per due order. Every firing must apply, or the check fails. Three ratios, one per count
//! (`--nocapture`). Bar 14, load, on the build box. No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

#[path = "../trigger_kind/shared_core.rs"]
mod shared;

use action::operation::Operation;
use base::id::{self, Uuid};
use engine::outcome::Outcome;
use engine::writer::Clock;
use sea_query::{Alias, ColumnDef, Expr, PostgresQueryBuilder, Query, Table};
use shared::{ok, run, shop, stocked, Automated, Lane};
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::time::{Duration, Instant};
use support::failure::Failure;

/// The due orders of each measurement, in order: three ratios.
const COUNTS: [usize; 3] = [16, 64, 128];
/// The worth every order states, the number a firing stamps on it.
const WORTH: i64 = 1;
/// A due time in the past (one microsecond after 1970), so every order is due when the kind is declared.
const PAST: i64 = 1;

fn ratio(top: u128, bottom: u128) -> Result<String, Failure> {
    let hundredths = top.checked_mul(100).and_then(|scaled| scaled.checked_div(bottom)).ok_or_else(|| Failure::overflow("the ratio of two times"))?;
    let whole = hundredths.checked_div(100).ok_or_else(|| Failure::overflow("the ratio of two times"))?;
    let part = hundredths.checked_rem(100).ok_or_else(|| Failure::overflow("the ratio of two times"))?;
    Ok(format!("{whole}.{part:02}x"))
}

/// A database of the lane's server with a table of one receipt per firing, filled for `count` orders in one transaction, each
/// insert built by sea-query's typed builder and bound through `sqlx::query`.
async fn plain(count: usize, lane: &Lane) -> Result<Duration, Failure> {
    let pool: PgPool = PgPoolOptions::new().max_connections(1).connect(&lane.url).await?;
    let table = format!("plain_fire_{}", id::issue()).replace('-', "");
    let create = Table::create()
        .table(Alias::new(table.as_str()))
        .col(ColumnDef::new(Alias::new("order_id")).binary().not_null())
        .col(ColumnDef::new(Alias::new("number")).big_integer().not_null())
        .to_string(PostgresQueryBuilder);
    let _created = sqlx::query(engine::store::Prepared::checked(create)).execute(&pool).await?;
    let started = Instant::now();
    let mut tx = pool.begin().await?;
    for _each in 0..count {
        let order: Vec<u8> = id::issue().as_bytes().to_vec();
        let mut insert = Query::insert();
        let _into = insert.into_table(Alias::new(table.as_str())).columns([Alias::new("order_id"), Alias::new("number")]);
        let _valued = insert.values([Expr::val(order.clone()), Expr::val(WORTH)])?;
        let (sql, _values) = insert.build(PostgresQueryBuilder);
        let _inserted = sqlx::query(engine::store::Prepared::checked(sql)).bind(order).bind(WORTH).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(started.elapsed())
}

/// A wall with `count` orders due at once, then the writer's look at its clock timed. Each firing must apply, once per order.
async fn engine(count: usize) -> Result<(Lane, Duration), Failure> {
    let (lane, world, writer, pool) = shop(Clock::System, Automated::Granting(vec![Operation::State])).await?;
    let orders = stocked(&world, &writer, &pool, count).await?;
    // A past due time on each order (its worth of 1 is stated at its start), then the kind declared last so the writer's first
    // look at its clock is the one measured.
    for order in &orders {
        let unit: Uuid = order.unit();
        ok(writer.apply(world.lapses(unit, PAST)?).await, "the order's due time")?;
    }
    ok(writer.apply(world.declares(world.expiring("lapse", shared::STAMP, 1)?).await?).await, "the kind that fires at the due time")?;
    let started = Instant::now();
    let mut fired = 0_usize;
    for _each in 0_i32..1_000_i32 {
        let outcomes = writer.due().await?;
        fired = fired.checked_add(outcomes.iter().filter(|outcome| matches!(outcome, Outcome::Applied(_))).count()).ok_or_else(|| Failure::overflow("the count of firings"))?;
        if fired >= count {
            break;
        }
        tokio::task::yield_now().await;
    }
    let elapsed = started.elapsed();
    if fired == count { Ok((lane, elapsed)) } else { Err(Failure::unequal("the firings applied through Writer::due", &count, &fired)) }
}

#[test]
fn load_a_scheduled_fire_written_plain_and_through_the_writers_due_look() -> Result<(), Failure> {
    run(async {
        let mut ratios = Vec::new();
        for count in COUNTS {
            let (lane, engine_time) = engine(count).await?;
            let plain_time = plain(count, &lane).await?;
            let one = ratio(engine_time.as_micros(), plain_time.as_micros())?;
            support::say!("fire {count}: plain {} us, engine {} us, engine to plain {one}", plain_time.as_micros(), engine_time.as_micros());
            ratios.push((count, one));
        }
        if ratios.len() == COUNTS.len() { Ok(()) } else { Err(Failure::unequal("the counts measured", &COUNTS, &ratios)) }
    })
}
