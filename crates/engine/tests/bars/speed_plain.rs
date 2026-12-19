//! The speed of a sale written plain against the same sale written through the engine (founder, 2026-11-16: "run the speed
//! comparison", after "you didn't measure pure supabase? what was your baseline?"). One sale takes one unit of stock from an
//! item to its buyer. Plain: what an app writes to its own Postgres today, one database transaction holding a guarded stock
//! update (it refuses a sale below zero) and an insert of the sale row, with no check, record or seal. Engine: one act with
//! one path, through the wall writer. Both on the same Postgres server, 4 writers at once, the same number of sales, the same
//! items. Each prints sales a second and its latency per sale at p50 and p99.

use crate::common::{Mounting as _, World, one, run, shown};
use base::id::{self, Uuid};
use engine::bind::Param;
use engine::outcome::Outcome;
use sea_query::{Alias, ColumnDef, Expr, ExprTrait, PostgresQueryBuilder, Query, Table, Value};
use sqlx::Connection;
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Barrier;
use tokio::task::JoinHandle;
pub(crate) use fixture::shared::{STOCK};

const WRITERS: usize = 4;
const SALES_PER_WRITER: usize = 2_500;
const ITEMS: usize = 200;
/// Sales a second and the latency at p50 and p99 of one side.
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
        Ok(format!("{side}: {} sales in {} ms, {per_second} sales a second, p50 {} us, p99 {} us", self.sales, self.elapsed.as_millis(), self.percentile(50)?, self.percentile(99)?))
    }
}

async fn execute(pool: &PgPool, sql: &str, values: Vec<Value>) -> Result<u64, String> {
    let mut query = sqlx::query(sql);
    for value in values {
        query = Param::of(value).map_err(shown)?.bind(query);
    }
    Ok(query.execute(pool).await.map_err(shown)?.rows_affected())
}

/// One plain sale: a guarded stock update and a sale row, in one database transaction. Returns whether it was taken.
async fn plain_sale(pool: &PgPool, stock: &str, sales: &str, item: &[u8]) -> Result<bool, String> {
    let mut connection = pool.acquire().await.map_err(shown)?;
    let mut transaction = connection.begin().await.map_err(shown)?;
    let (update, values) = Query::update()
        .table(Alias::new(stock))
        .value(Alias::new("qty"), Expr::col(Alias::new("qty")).sub(1_i64))
        .and_where(Expr::col(Alias::new("item")).eq(Expr::val(item.to_vec())))
        .and_where(Expr::col(Alias::new("qty")).gte(1_i64))
        .build(PostgresQueryBuilder);
    let mut query = sqlx::query(&update);
    for value in values.0 {
        query = Param::of(value).map_err(shown)?.bind(query);
    }
    let taken = query.execute(&mut *transaction).await.map_err(shown)?.rows_affected() == 1;
    if taken {
        let mut insert = Query::insert();
        let _into = insert.into_table(Alias::new(sales)).columns([Alias::new("id"), Alias::new("item"), Alias::new("qty")]);
        let _valued = insert.values([Expr::val(id::issue().as_bytes().to_vec()), Expr::val(item.to_vec()), Expr::val(1_i64)]).map_err(shown)?;
        let (sql, values) = insert.build(PostgresQueryBuilder);
        let mut query = sqlx::query(&sql);
        for value in values.0 {
            query = Param::of(value).map_err(shown)?.bind(query);
        }
        let _inserted: sqlx::postgres::PgQueryResult = query.execute(&mut *transaction).await.map_err(shown)?;
    }
    transaction.commit().await.map_err(shown)?;
    Ok(taken)
}

#[test]
fn load_a_sale_written_plain_and_through_the_engine_side_by_side() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;

        // The same items on both sides: ITEMS units of STOCK each.
        let mut items: Vec<Uuid> = Vec::new();
        for _item in 0..ITEMS {
            items.push(world.began(&writer, World::sides(false, true), STOCK, "an item").await?);
        }
        let mut buyers: Vec<Uuid> = Vec::new();
        for _buyer in 0..WRITERS {
            buyers.push(world.began(&writer, World::sides(false, true), 0, "a buyer").await?);
        }
        let pool = PgPoolOptions::new().max_connections(u32::try_from(WRITERS).map_err(shown)?).connect(&lane.url).await.map_err(shown)?;
        let suffix = id::issue().simple().to_string();
        let (stock, sales) = (format!("plain_stock_{suffix}"), format!("plain_sales_{suffix}"));
        let create_stock = Table::create()
            .table(Alias::new(stock.as_str()))
            .col(ColumnDef::new(Alias::new("item")).binary().not_null().primary_key())
            .col(ColumnDef::new(Alias::new("qty")).big_integer().not_null())
            .to_string(PostgresQueryBuilder);
        let create_sales = Table::create()
            .table(Alias::new(sales.as_str()))
            .col(ColumnDef::new(Alias::new("id")).binary().not_null().primary_key())
            .col(ColumnDef::new(Alias::new("item")).binary().not_null())
            .col(ColumnDef::new(Alias::new("qty")).big_integer().not_null())
            .to_string(PostgresQueryBuilder);
        let _made: u64 = execute(&pool, &create_stock, Vec::new()).await?;
        let _made: u64 = execute(&pool, &create_sales, Vec::new()).await?;
        for item in &items {
            let mut insert = Query::insert();
            let _into = insert.into_table(Alias::new(stock.as_str())).columns([Alias::new("item"), Alias::new("qty")]);
            let _valued = insert.values([Expr::val(item.as_bytes().to_vec()), Expr::val(STOCK)]).map_err(shown)?;
            let (sql, values) = insert.build(PostgresQueryBuilder);
            let _inserted: u64 = execute(&pool, &sql, values.0).await?;
        }

        // Plain: WRITERS tasks, each SALES_PER_WRITER sales over the items in turn.
        let gate = Arc::new(Barrier::new(WRITERS));
        let items = Arc::new(items);
        let started = Instant::now();
        let mut handles: Vec<JoinHandle<Result<Vec<Duration>, String>>> = Vec::new();
        for writer_place in 0..WRITERS {
            let (pool, gate, items, stock, sales) = (pool.clone(), Arc::clone(&gate), Arc::clone(&items), stock.clone(), sales.clone());
            handles.push(tokio::spawn(async move {
                let _leader = gate.wait().await;
                let mut latencies = Vec::with_capacity(SALES_PER_WRITER);
                for sale in 0..SALES_PER_WRITER {
                    let place = sale.checked_mul(WRITERS).and_then(|scaled| scaled.checked_add(writer_place)).and_then(|at| at.checked_rem(ITEMS)).ok_or_else(|| String::from("a place past usize"))?;
                    let item = items.get(place).ok_or_else(|| String::from("no item"))?;
                    let one_sale = Instant::now();
                    if !plain_sale(&pool, &stock, &sales, item.as_bytes()).await? {
                        return Err(String::from("a plain sale was refused with stock left"));
                    }
                    latencies.push(one_sale.elapsed());
                }
                Ok(latencies)
            }));
        }
        let mut plain = Measured { sales: 0, elapsed: Duration::ZERO, latencies: Vec::new() };
        for handle in handles {
            plain.latencies.extend(handle.await.map_err(shown)??);
        }
        plain.elapsed = started.elapsed();
        plain.sales = plain.latencies.len();

        // Engine: the same, each sale one act with one path from the item to its writer's buyer.
        let gate = Arc::new(Barrier::new(WRITERS));
        let started = Instant::now();
        let mut handles: Vec<JoinHandle<Result<Vec<Duration>, String>>> = Vec::new();
        for writer_place in 0..WRITERS {
            let (world, writer, gate, items) = (world.clone(), writer.clone(), Arc::clone(&gate), Arc::clone(&items));
            let buyer = buyers.get(writer_place).copied().ok_or_else(|| String::from("no buyer"))?;
            handles.push(tokio::spawn(async move {
                let _leader = gate.wait().await;
                let mut latencies = Vec::with_capacity(SALES_PER_WRITER);
                for sale in 0..SALES_PER_WRITER {
                    let place = sale.checked_mul(WRITERS).and_then(|scaled| scaled.checked_add(writer_place)).and_then(|at| at.checked_rem(ITEMS)).ok_or_else(|| String::from("a place past usize"))?;
                    let item = items.get(place).copied().ok_or_else(|| String::from("no item"))?;
                    let command = world.command("a sale", vec![world.path(1, item, buyer)?])?;
                    let one_sale = Instant::now();
                    match writer.apply(command).await.map_err(shown)? {
                        Outcome::Applied(_) => latencies.push(one_sale.elapsed()),
                        other @ (Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) => return Err(format!("a sale through the engine was not applied: {other:?}")),
                    }
                }
                Ok(latencies)
            }));
        }
        let mut engine_side = Measured { sales: 0, elapsed: Duration::ZERO, latencies: Vec::new() };
        for handle in handles {
            engine_side.latencies.extend(handle.await.map_err(shown)??);
        }
        engine_side.elapsed = started.elapsed();
        engine_side.sales = engine_side.latencies.len();

        println!("speed: {WRITERS} writers, {SALES_PER_WRITER} sales each, {ITEMS} items of {STOCK}");
        println!("speed {}", plain.line("plain Postgres")?);
        println!("speed {}", engine_side.line("through the engine")?);
        Ok(())
    })
}
