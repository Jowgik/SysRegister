//! What one act costs the database (founder, 2026-11-16: "why we are slow?", "how long for the numbers>?"): Postgres's own
//! counters for the engine's database (rows inserted, transactions committed, blocks written) and the rows each table gained,
//! read before and after 1,000 sales through the engine, each one act with one path. Printed per act.

use crate::common::{Mounting as _, World, one, run, shown};
use base::id::Uuid;
use engine::outcome::Outcome;
use sea_query::{Alias, Expr, ExprTrait, PostgresQueryBuilder, Query};
use sqlx::Row;
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::collections::BTreeMap;
use std::time::Instant;

const SALES: usize = 1_000;

/// Postgres's counters for one database, and the row count of each table of its public schema.
#[derive(Debug, Clone)]
struct Counters {
    inserted: i64,
    committed: i64,
    blocks_written: i64,
    rows: BTreeMap<String, i64>,
}

async fn counters(pool: &PgPool, database: &str) -> Result<Counters, String> {
    // Postgres publishes a database's counters at the end of each transaction of every session; a fresh snapshot is read.
    let (sql, values) = Query::select()
        .columns([Alias::new("tup_inserted"), Alias::new("xact_commit"), Alias::new("blks_hit")])
        .from(Alias::new("pg_stat_database"))
        .and_where(Expr::col(Alias::new("datname")).eq(Expr::val(database)))
        .build(PostgresQueryBuilder);
    let mut query = sqlx::query(&sql);
    for value in values.0 {
        query = engine::bind::Param::of(value).map_err(shown)?.bind(query);
    }
    let row = query.fetch_one(pool).await.map_err(shown)?;
    let inserted: i64 = row.try_get(0_usize).map_err(shown)?;
    let committed: i64 = row.try_get(1_usize).map_err(shown)?;
    let blocks_written: i64 = row.try_get(2_usize).map_err(shown)?;
    let (sql, values) = Query::select()
        .columns([Alias::new("relname"), Alias::new("n_tup_ins")])
        .from(Alias::new("pg_stat_user_tables"))
        .build(PostgresQueryBuilder);
    let mut query = sqlx::query(&sql);
    for value in values.0 {
        query = engine::bind::Param::of(value).map_err(shown)?.bind(query);
    }
    let mut rows = BTreeMap::new();
    for table in query.fetch_all(pool).await.map_err(shown)? {
        let name: String = table.try_get(0_usize).map_err(shown)?;
        let count: i64 = table.try_get(1_usize).map_err(shown)?;
        let _replaced: Option<i64> = rows.insert(name, count);
    }
    Ok(Counters { inserted, committed, blocks_written, rows })
}

fn per_act(after: i64, before: i64) -> Result<String, String> {
    let gained = after.checked_sub(before).ok_or_else(|| String::from("a counter went back"))?;
    let acts = i64::try_from(SALES).map_err(shown)?;
    let whole = gained.checked_div(acts).ok_or_else(|| String::from("no acts"))?;
    let rest = gained.checked_rem(acts).ok_or_else(|| String::from("no acts"))?;
    Ok(format!("{gained} in all, {whole} and {rest}/{acts} per act"))
}

#[test]
fn load_what_one_act_costs_the_database_in_rows_commits_and_tables() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let item: Uuid = world.began(&writer, World::sides(false, true), 1_000_000, "an item").await?;
        let buyer: Uuid = world.began(&writer, World::sides(false, true), 0, "a buyer").await?;
        let database = lane.url.rsplit_once('/').map(|(_server, name)| name.to_owned()).ok_or_else(|| String::from("the lane's url has no database name"))?;
        let pool = PgPoolOptions::new().max_connections(1).connect(&lane.url).await.map_err(shown)?;
        // The counters are published at transaction end; one read first settles every earlier write's counts.
        let _settle = counters(&pool, &database).await?;
        let before = counters(&pool, &database).await?;
        let started = Instant::now();
        for _sale in 0..SALES {
            match writer.apply(world.command("a sale", vec![world.path(1, item, buyer)?])?).await.map_err(shown)? {
                Outcome::Applied(_) => {}
                other @ (Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) => return Err(format!("a sale was not applied: {other:?}")),
            }
        }
        let took = started.elapsed();
        tokio::time::sleep(std::time::Duration::from_millis(600)).await;
        let after = counters(&pool, &database).await?;
        println!("cost: {SALES} sales one after another in {} ms, {} us an act", took.as_millis(), took.as_micros().checked_div(u128::try_from(SALES).map_err(shown)?).ok_or_else(|| String::from("no acts"))?);
        println!("cost rows inserted: {}", per_act(after.inserted, before.inserted)?);
        println!("cost transactions committed: {}", per_act(after.committed, before.committed)?);
        println!("cost blocks hit: {}", per_act(after.blocks_written, before.blocks_written)?);
        for (table, count) in &after.rows {
            let earlier = before.rows.get(table).copied().ok_or_else(|| format!("no count before for {table}"))?;
            if *count != earlier {
                println!("cost table {table}: {}", per_act(*count, earlier)?);
            }
        }
        Ok(())
    })
}
