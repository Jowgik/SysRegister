//! A sale written plain against the same sale sent through the engine as a call of a declared operation kind (founder-rulings.md,
//! 2026-11-17: "I can accept 1.5x than postgres at max"). One sale takes one unit of stock from an item to its buyer, as
//! `tests/bars/speed_plain.rs` writes it. Plain: one database transaction holding a guarded stock update (it refuses a sale below
//! zero) and a sale row, with no check, record or seal. Engine: one act that calls the operation kind `sale` (one step, Move), its
//! one path from an item of the kind `item` (it may hold, never owe, so a sale below zero is refused) to a buyer of the kind
//! `buyer`. Both on the same Postgres server, the same items and stock, the same number of sales, by 1, 4 and 8 callers, in two
//! rounds (the other check of this target runs beside the first). Each prints sales a second, p50 and p99, and the engine to
//! plain ratio of the time and of each percentile (`--nocapture`). Bar 14, load, on the build box. No assert macro (clippy.toml).

use super::{World, applied, engine_on, founded};
use fixture::carry::{Carrier as _, Project as _};
use fixture::held::{opened, valued};

mod split;
use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use engine::bind::Param;
use engine::command::{Command, Declare, DeclaringCommand};
use engine::walls::Walls;
use engine::writer::Writer;
use base::id as measure;
use record::path::Move;
use record::value::{Permit, Sides};
use sea_query::{Alias, ColumnDef, Expr, ExprTrait, PostgresQueryBuilder, Query, Table, Value};
use sqlx::Connection;
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::{PgPool, PgPoolOptions, Postgres};
use std::sync::Arc;
use std::time::{Duration, Instant};
use support::failure::Failure;
use tokio::sync::Barrier;
use tokio::task::JoinHandle;
use unit::operations::{Operation, ParameterType, Bound};
pub(crate) use fixture::shared::{BUYER, STOCK};

/// The callers of each measurement, in order.
const CALLERS: [usize; 3] = [1, 4, 8];
/// The sales of one measurement, shared out evenly among its callers.
const SALES: usize = 800;
/// The rounds of every measurement.
const ROUNDS: usize = 2;
const ITEMS: usize = 200;
const ITEM: &str = "item";
const TREASURY: &str = "treasury";
const SALE: &str = "sale";
/// An item and a buyer may hold and never owe.
const HOLDS: Sides = Sides::declare(Permit::Refused, Permit::Allowed);
/// The treasury the items' stock comes from may owe and hold.
const OWES: Sides = Sides::declare(Permit::Allowed, Permit::Allowed);

/// The sales of one side and caller count: how long they took in all and each one's latency.
#[derive(Debug)]
struct Measured {
    elapsed: Duration,
    latencies: Vec<Duration>,
}

impl Measured {
    fn percentile(&self, per_hundred: usize) -> Result<u128, Failure> {
        let mut sorted: Vec<Duration> = self.latencies.clone();
        sorted.sort_unstable();
        let place = sorted.len().checked_mul(per_hundred).and_then(|scaled| scaled.checked_div(100)).ok_or_else(|| Failure::overflow("the place of a percentile"))?;
        let place = place.min(sorted.len().checked_sub(1).ok_or_else(|| Failure::missing("latency measured", &sorted))?);
        sorted.get(place).map(Duration::as_micros).ok_or_else(|| Failure::missing("latency measured at this place", &(place, &sorted)))
    }

    fn line(&self) -> Result<String, Failure> {
        let sales = self.latencies.len();
        let per_second = u128::try_from(sales)?.checked_mul(1_000_000).and_then(|scaled| scaled.checked_div(self.elapsed.as_micros().max(1))).ok_or_else(|| Failure::overflow("the sales a second"))?;
        Ok(format!("{sales} sales in {} ms, {per_second} sales a second, p50 {} us, p99 {} us", self.elapsed.as_millis(), self.percentile(50)?, self.percentile(99)?))
    }
}

/// `top` over `bottom` to two places, as text.
fn ratio(top: u128, bottom: u128) -> Result<String, Failure> {
    let hundredths = top.checked_mul(100).and_then(|scaled| scaled.checked_div(bottom)).ok_or_else(|| Failure::overflow("the ratio of two times"))?;
    let whole = hundredths.checked_div(100).ok_or_else(|| Failure::overflow("the ratio of two times"))?;
    let part = hundredths.checked_rem(100).ok_or_else(|| Failure::overflow("the ratio of two times"))?;
    Ok(format!("{whole}.{part:02}x"))
}

/// The item a caller sells from at its `sale`th sale: the callers take the items in turn.
fn place(sale: usize, callers: usize, caller: usize) -> Result<usize, Failure> {
    sale.checked_mul(callers).and_then(|scaled| scaled.checked_add(caller)).and_then(|at| at.checked_rem(ITEMS)).ok_or_else(|| Failure::overflow("the place of the item a caller sells from"))
}

async fn execute(pool: &PgPool, sql: &str, values: Vec<Value>) -> Result<u64, Failure> {
    let mut query = sqlx::query(engine::store::Prepared::checked(sql.to_owned()));
    for value in values {
        query = Param::of(value)?.bind(query);
    }
    Ok(query.execute(pool).await?.rows_affected())
}

/// One plain sale, as `tests/bars/speed_plain.rs` writes it: a guarded stock update and a sale row, in one database transaction.
/// Returns whether it was taken.
async fn plain_sale(pool: &PgPool, stock: &str, sales: &str, item: &[u8]) -> Result<bool, Failure> {
    let mut connection = pool.acquire().await?;
    let mut transaction = connection.begin().await?;
    let (update, values) = Query::update()
        .table(Alias::new(stock))
        .value(Alias::new("qty"), Expr::col(Alias::new("qty")).sub(1_i64))
        .and_where(Expr::col(Alias::new("item")).eq(Expr::val(item.to_vec())))
        .and_where(Expr::col(Alias::new("qty")).gte(1_i64))
        .build(PostgresQueryBuilder);
    let mut query = sqlx::query(engine::store::Prepared::checked(update));
    for value in values.0 {
        query = Param::of(value)?.bind(query);
    }
    let taken = query.execute(&mut *transaction).await?.rows_affected() == 1;
    if taken {
        let mut insert = Query::insert();
        let _into = insert.into_table(Alias::new(sales)).columns([Alias::new("id"), Alias::new("item"), Alias::new("qty")]);
        let _valued = insert.values([Expr::val(id::issue().as_bytes().to_vec()), Expr::val(item.to_vec()), Expr::val(1_i64)])?;
        let (sql, values) = insert.build(PostgresQueryBuilder);
        let mut query = sqlx::query(engine::store::Prepared::checked(sql));
        for value in values.0 {
            query = Param::of(value)?.bind(query);
        }
        let _inserted: sqlx::postgres::PgQueryResult = query.execute(&mut *transaction).await?;
    }
    transaction.commit().await?;
    Ok(taken)
}

/// The plain side: a database of its own on the server `DATABASE_URL` names, its stock and sales tables, `ITEMS` items of `STOCK`.
struct Plain {
    pool: PgPool,
    stock: String,
    sales: String,
    items: Arc<Vec<Uuid>>,
}

impl std::fmt::Debug for Plain {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("Plain").field("stock", &self.stock).field("sales", &self.sales).finish_non_exhaustive()
    }
}

impl Plain {
    async fn new() -> Result<Self, Failure> {
        let named = std::env::var("DATABASE_URL").map_err(|why| Failure::variable("DATABASE_URL", why))?;
        let (server, _database) = named.rsplit_once('/').ok_or_else(|| Failure::missing("database name", "DATABASE_URL"))?;
        let url = format!("{server}/{}", format!("plain_{}", id::issue()).replace('-', ""));
        Postgres::create_database(&url).await?;
        let most = CALLERS.iter().copied().max().ok_or_else(|| Failure::missing("count of callers", &CALLERS))?;
        let pool = PgPoolOptions::new().max_connections(u32::try_from(most)?).connect(&url).await?;
        let (stock, sales) = (String::from("plain_stock"), String::from("plain_sales"));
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
        let mut items = Vec::with_capacity(ITEMS);
        for _item in 0..ITEMS {
            let item = id::issue();
            let mut insert = Query::insert();
            let _into = insert.into_table(Alias::new(stock.as_str())).columns([Alias::new("item"), Alias::new("qty")]);
            let _valued = insert.values([Expr::val(item.as_bytes().to_vec()), Expr::val(STOCK)])?;
            let (sql, values) = insert.build(PostgresQueryBuilder);
            let _inserted: u64 = execute(&pool, &sql, values.0).await?;
            items.push(item);
        }
        Ok(Self { pool, stock, sales, items: Arc::new(items) })
    }

    /// `SALES` plain sales by `callers` at once.
    async fn measured(&self, callers: usize) -> Result<Measured, Failure> {
        let each = SALES.checked_div(callers).ok_or_else(|| Failure::overflow("the sales a caller"))?;
        let gate = Arc::new(Barrier::new(callers));
        let started = Instant::now();
        let mut handles: Vec<JoinHandle<Result<Vec<Duration>, Failure>>> = Vec::new();
        for caller in 0..callers {
            let (pool, gate, items, stock, sales) = (self.pool.clone(), Arc::clone(&gate), Arc::clone(&self.items), self.stock.clone(), self.sales.clone());
            handles.push(tokio::spawn(async move {
                let _leader = gate.wait().await;
                let mut latencies = Vec::with_capacity(each);
                for sale in 0..each {
                    let item = items.get(place(sale, callers, caller)?).ok_or_else(|| Failure::missing("item at the place of this sale of this caller", &(items.len(), caller)))?;
                    let one_sale = Instant::now();
                    if !plain_sale(&pool, &stock, &sales, item.as_bytes()).await? {
                        return Err(Failure::unequal("whether a plain sale with stock left is taken", &true, &false));
                    }
                    latencies.push(one_sale.elapsed());
                }
                Ok::<Vec<Duration>, Failure>(latencies)
            }));
        }
        let mut latencies = Vec::with_capacity(SALES);
        for handle in handles {
            latencies.extend(handle.await??);
        }
        Ok(Measured { elapsed: started.elapsed(), latencies })
    }
}

/// The engine side: a founded wall that holds the measure of the stock, the kinds item, buyer and treasury and the operation kind
/// sale, `ITEMS` items of `STOCK` each moved from the treasury, and one buyer for each caller of the most callers.
struct Engine {
    _walls: Walls,
    writer: Writer,
    world: Arc<World>,
    held: Uuid,
    items: Arc<Vec<Uuid>>,
    buyers: Vec<Uuid>,
}

impl std::fmt::Debug for Engine {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("Engine").field("held", &self.held).field("buyers", &self.buyers).finish_non_exhaustive()
    }
}

/// The operation kind sale: one step, Move, its grant Move: the amount is the parameter `amount`, the unit the stock leaves the unit
/// parameter `item`, the unit it reaches the unit parameter `buyer`.
fn sale_kind(held: Uuid) -> Result<Operation, Failure> {
    let parameters = [
        ("amount", ParameterType::Fact(FactType::Amount)),
        ("item", ParameterType::Unit(String::from(ITEM))),
        ("buyer", ParameterType::Unit(String::from(BUYER))),
    ];
    Ok(Operation::declared(&parameters, Primitive::Move, vec![Bound::path(held, "amount", "item", "buyer")?], &[])?)
}

/// One sale through the engine: a call of the operation kind sale whose one path moves one unit of stock from `item` to `buyer`.
fn sale(world: &World, item: Uuid, buyer: Uuid) -> Result<Command, Failure> {
    // The call is handed alone: the path is the step of the operation kind sale, which the writer expands from the units handed in.
    Ok(Command::new(world.signer()?, String::from("a sale"), Vec::new())?
        .calling_handing(SALE, 1, Primitive::Move, &[("amount", FactValue::amount(1)?)], &[("item", item), ("buyer", buyer)])?)
}

impl Engine {
    async fn new() -> Result<Self, Failure> {
        let walls = engine_on().await?;
        let mut world = World::new();
        let (writer, project) = founded(&walls, &mut world).await?;
        let held = measure::parse(&measure::issue().to_string())?;
        let declaring = DeclaringCommand::new(world.signer()?, String::from("declares the measure of the stock"))?.declaring(Declare::Measure(held));
        applied(writer.apply(declaring).await, "the measure is declared")?;
        let project_declaring = DeclaringCommand::new(project.world.signer()?, String::from("declares the measure of the stock"))?.declaring(Declare::Measure(held));
        applied(project.writer.apply(project_declaring).await, "the project declares the measure")?;
        let (item_kind, buyer_kind, treasury_kind) = (world.version_of(ITEM, valued(&world, held, HOLDS)?)?, world.version_of(BUYER, valued(&world, held, HOLDS)?)?, world.version_of(TREASURY, valued(&world, held, OWES)?)?);
        applied(writer.apply(world.carrying(&walls, &project, &item_kind).await?).await, "the item kind")?;
        applied(writer.apply(world.carrying(&walls, &project, &buyer_kind).await?).await, "the buyer kind")?;
        applied(writer.apply(world.carrying(&walls, &project, &treasury_kind).await?).await, "the treasury kind")?;
        applied(writer.apply(world.carries(&walls, &project, SALE, sale_kind(held)?).await?).await, "the operation kind sale")?;
        let treasury = opened(&world, &treasury_kind)?;
        let mut starting = world.command("starts the treasury, the items and the buyers")?.starting(treasury.clone());
        let mut items = Vec::with_capacity(ITEMS);
        for _item in 0..ITEMS {
            let item = opened(&world, &item_kind)?;
            items.push(item.unit());
            starting = starting.starting(item);
        }
        let most = CALLERS.iter().copied().max().ok_or_else(|| Failure::missing("count of callers", &CALLERS))?;
        let mut buyers = Vec::with_capacity(most);
        for _buyer in 0..most {
            let buyer = opened(&world, &buyer_kind)?;
            buyers.push(buyer.unit());
            starting = starting.starting(buyer);
        }
        applied(writer.apply(starting).await, "the treasury, the items and the buyers start")?;
        for stocked in items.chunks(100) {
            let mut paths = Vec::with_capacity(stocked.len());
            for item in stocked {
                paths.push(Move::declared(held, STOCK, treasury.unit(), *item)?);
            }
            applied(writer.apply(Command::new(world.signer()?, String::from("the stock of a hundred items"), paths)?).await, "the items are stocked")?;
        }
        Ok(Self { _walls: walls, writer, world: Arc::new(world), held, items: Arc::new(items), buyers })
    }

    /// `SALES` sales through the engine by `callers` at once, each caller selling to a buyer of its own.
    async fn measured(&self, callers: usize) -> Result<Measured, Failure> {
        let each = SALES.checked_div(callers).ok_or_else(|| Failure::overflow("the sales a caller"))?;
        let gate = Arc::new(Barrier::new(callers));
        let started = Instant::now();
        let mut handles: Vec<JoinHandle<Result<Vec<Duration>, Failure>>> = Vec::new();
        for caller in 0..callers {
            let (writer, world, gate, items) = (self.writer.clone(), Arc::clone(&self.world), Arc::clone(&gate), Arc::clone(&self.items));
            let buyer = self.buyers.get(caller).copied().ok_or_else(|| Failure::missing("buyer of this caller", &(caller, &self.buyers)))?;
            handles.push(tokio::spawn(async move {
                let _leader = gate.wait().await;
                let mut latencies = Vec::with_capacity(each);
                for sold in 0..each {
                    let item = items.get(place(sold, callers, caller)?).copied().ok_or_else(|| Failure::missing("item at the place of this sale of this caller", &(items.len(), caller)))?;
                    let command = sale(&world, item, buyer)?;
                    let one_sale = Instant::now();
                    applied(writer.apply(command).await, "a sale through the engine")?;
                    latencies.push(one_sale.elapsed());
                }
                Ok::<Vec<Duration>, Failure>(latencies)
            }));
        }
        let mut latencies = Vec::with_capacity(SALES);
        for handle in handles {
            latencies.extend(handle.await??);
        }
        Ok(Measured { elapsed: started.elapsed(), latencies })
    }
}

#[test]
fn load_a_sale_plain_and_as_a_call_of_an_operation_kind_by_one_four_and_eight_callers() -> Result<(), Failure> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(8).enable_all().build()?;
    runtime.block_on(async {
        let began = Instant::now();
        let plain = Plain::new().await?;
        let engine = Engine::new().await?;
        support::say!("kind speed: set up in {} ms: {ITEMS} items of {STOCK} on each side, {SALES} sales a measurement", began.elapsed().as_millis());
        let mut table = Vec::new();
        for round in 1..=ROUNDS {
            support::say!("kind speed: round {round} begins at {} ms", began.elapsed().as_millis());
            for callers in CALLERS {
                let plain_side = plain.measured(callers).await?;
                let engine_side = engine.measured(callers).await?;
                support::say!("kind speed: round {round}, {callers} callers, plain Postgres: {}", plain_side.line()?);
                support::say!("kind speed: round {round}, {callers} callers, a call of the operation kind sale: {}", engine_side.line()?);
                let (time, p50, p99) = (
                    ratio(engine_side.elapsed.as_micros(), plain_side.elapsed.as_micros())?,
                    ratio(engine_side.percentile(50)?, plain_side.percentile(50)?)?,
                    ratio(engine_side.percentile(99)?, plain_side.percentile(99)?)?,
                );
                support::say!("kind speed: round {round}, {callers} callers, engine to plain: time {time}, p50 {p50}, p99 {p99}");
                table.push((round, callers, time, p50, p99));
            }
        }
        support::say!("kind speed: (round, callers, engine to plain time, p50, p99): {table:?}");
        if Some(table.len()) == ROUNDS.checked_mul(CALLERS.len()) { Ok(()) } else { Err(Failure::unequal("the measurements, one a round and a caller count", &(ROUNDS, CALLERS), &table)) }
    })
}
