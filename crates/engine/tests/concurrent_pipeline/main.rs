//! Several callers on one wall, with batches in flight on several connections at once (docs/design.md, section 8: "Writers work in
//! parallel, as Postgres does, while every promise holds"; section 9: "One sequence per wall orders everything"). Eight callers
//! on one wall each start a buyer and, without waiting for the answer, sell to it, so a batch holds a row that names a row an
//! earlier batch in flight wrote (the references of the schema, checked against the rows committed): every act applies, no batch
//! of the run was rolled back (the database's rollback count does not move), and the run is the one a single caller replays: every
//! stored command run again in sequence on a second database gives the same blocks, paths and versions
//! (`Record::check`: 0 findings). No assert macro (clippy.toml): each check returns `Result<(), String>`.

use action::operation::Operation as Primitive;
use base::fact::FactValue;
use base::id::Uuid;
use engine::command::{Command, Declare, DeclaringCommand};
use engine::recorded::Record;
use base::id as measure;
use record::path::Move;
use record::value::{Permit, Sides};
use sea_query::{Alias, Expr, ExprTrait, PostgresQueryBuilder, Query};
use sqlx::Row;
use sqlx::postgres::PgPoolOptions;

use std::sync::Arc;
use tokio::sync::Barrier;
use tokio::task::JoinHandle;
use unit::operations::{Operation, Bound};
use fixture::lane::{found, lane};
use fixture::outcome::{ok, shown};
use fixture::world::World;
pub(crate) use fixture::shared::{BUYER, STOCK};
use fixture::carry::{Carrier as _, Project};
use fixture::held::{opened, valued};

const ITEM: &str = "item";
const TREASURY: &str = "treasury";
const SALE: &str = "sale";
/// The callers at once, and the buyers each starts and sells to.
const CALLERS: usize = 8;
const EACH: usize = 25;
const ITEMS: usize = 40;
const HOLDS: Sides = Sides::declare(Permit::Refused, Permit::Allowed);
const OWES: Sides = Sides::declare(Permit::Allowed, Permit::Allowed);

/// A call of the sale: it hands the item and the buyer, and the amount 1; the writer makes the move from the sale's path step.
fn sale(world: &World, item: Uuid, buyer: Uuid) -> Result<Command, String> {
    Command::new(world.received()?, String::from("a sale"), Vec::new())
        .map_err(shown)?
        .calling_handing(SALE, 1, Primitive::Move, &[("amount", FactValue::amount(1).map_err(shown)?)], &[("item", item), ("buyer", buyer)])
        .map_err(shown)
}

/// The number of database transactions rolled back so far on the database `url` names (`pg_stat_database`, which a backend brings up to
/// date when it has been idle ten seconds, so it is read after twelve): a batch the engine drops or the database refuses is one.
async fn rolled_back(url: &str) -> Result<i64, String> {
    tokio::time::sleep(std::time::Duration::from_secs(12)).await;
    let (_server, database) = url.rsplit_once('/').ok_or_else(|| String::from("a url with no database name"))?;
    let pool = PgPoolOptions::new().max_connections(1).connect(url).await.map_err(shown)?;
    let (sql, values) = Query::select()
        .column(Alias::new("xact_rollback"))
        .from(Alias::new("pg_stat_database"))
        .and_where(Expr::col(Alias::new("datname")).eq(database))
        .build(PostgresQueryBuilder);
    let mut query = sqlx::query(&sql);
    for value in values.0 {
        query = engine::bind::Param::of(value).map_err(shown)?.bind(query);
    }
    let row = query.fetch_one(&pool).await.map_err(shown)?;
    row.try_get::<i64, usize>(0).map_err(shown)
}

#[test]
fn concurrent_callers_on_one_wall_make_the_wall_a_single_caller_replays() -> Result<(), String> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(8).enable_all().build().map_err(shown)?;
    runtime.block_on(async {
        let lane = lane().await?;
        let (walls, url) = (&lane.walls, lane.url.clone());
        let wall = found(&lane, World::generic(), &engine::grant::operations().collect::<Vec<_>>()).await?;
        let (world, writer) = (wall.world, wall.writer);
        let project = *wall.project.ok_or_else(|| String::from("the wall moves to no project's kinds"))?;
        let held = measure::parse(&measure::issue().to_string()).map_err(shown)?;
        let declaring = DeclaringCommand::new(world.received()?, String::from("declares the measure of the stock")).map_err(shown)?.declaring(Declare::Measure(held));
        ok(writer.apply(declaring).await, "the measure is declared")?;
        let project_declaring = DeclaringCommand::new(project.world.received()?, String::from("declares the measure of the stock")).map_err(shown)?.declaring(Declare::Measure(held));
        ok(project.writer.apply(project_declaring).await, "the project declares the measure")?;
        let (item_kind, buyer_kind, treasury_kind) = (world.version_of(ITEM, valued(&world, held, HOLDS)?)?, world.version_of(BUYER, valued(&world, held, HOLDS)?)?, world.version_of(TREASURY, valued(&world, held, OWES)?)?);
        ok(writer.apply(world.carrying(walls, &project, &item_kind).await?).await, "the item kind")?;
        ok(writer.apply(world.carrying(walls, &project, &buyer_kind).await?).await, "the buyer kind")?;
        ok(writer.apply(world.carrying(walls, &project, &treasury_kind).await?).await, "the treasury kind")?;
        let parameters = [("amount", unit::operations::ParameterType::Fact(base::fact::FactType::Amount)), ("item", unit::operations::ParameterType::Unit(ITEM.to_owned())), ("buyer", unit::operations::ParameterType::Unit(BUYER.to_owned()))];
        let sale_kind = Operation::declared(&parameters, Primitive::Move, vec![Bound::path(held, "amount", "item", "buyer").map_err(shown)?], &[]).map_err(shown)?;
        ok(writer.apply(world.carrying(walls, &project, &world.version_of(SALE, sale_kind)?).await?).await, "the operation kind sale")?;
        let treasury = opened(&world, &treasury_kind)?;
        let mut starting = world.command("starts the treasury and the items", Vec::new())?.starting(treasury.clone());
        let mut items = Vec::with_capacity(ITEMS);
        for _item in 0..ITEMS {
            let item = opened(&world, &item_kind)?;
            items.push(item.unit());
            starting = starting.starting(item);
        }
        ok(writer.apply(starting).await, "the treasury and the items start")?;
        let mut paths = Vec::with_capacity(items.len());
        for item in &items {
            paths.push(Move::declared(held, STOCK, treasury.unit(), *item).map_err(shown)?);
        }
        ok(writer.apply(Command::new(world.received()?, String::from("the stock of the items"), paths).map_err(shown)?).await, "the items are stocked")?;

        let before = rolled_back(&url).await?;
        // Eight callers at once: each starts a buyer and, without waiting for its answer, sells to it.
        let world = Arc::new(world);
        let items = Arc::new(items);
        let gate = Arc::new(Barrier::new(CALLERS));
        let mut handles: Vec<JoinHandle<Result<usize, String>>> = Vec::new();
        for caller in 0..CALLERS {
            let (writer, world, items, gate, buyer_kind) = (writer.clone(), Arc::clone(&world), Arc::clone(&items), Arc::clone(&gate), buyer_kind.clone());
            handles.push(tokio::spawn(async move {
                let _leader = gate.wait().await;
                let mut done = 0_usize;
                for round in 0..EACH {
                    let buyer = opened(&*world, &buyer_kind)?;
                    let at = caller.checked_mul(EACH).and_then(|scaled| scaled.checked_add(round)).and_then(|place| place.checked_rem(ITEMS)).ok_or_else(|| String::from("a place past usize"))?;
                    let item = items.get(at).copied().ok_or_else(|| String::from("no item"))?;
                    let sold = sale(&world, item, buyer.unit())?;
                    let starts = writer.submit(world.command("starts a buyer", Vec::new())?.starting(buyer)).await.map_err(shown)?;
                    let sells = writer.submit(sold).await.map_err(shown)?;
                    ok(starts.await.map_err(shown)?, "a buyer starts")?;
                    ok(sells.await.map_err(shown)?, "a sale to the buyer just started")?;
                    done = done.checked_add(2).ok_or_else(|| String::from("a count past usize"))?;
                }
                Ok(done)
            }));
        }
        let mut acts = 0_usize;
        for handle in handles {
            acts = acts.checked_add(handle.await.map_err(shown)??).ok_or_else(|| String::from("a count past usize"))?;
        }
        let wanted = CALLERS.checked_mul(EACH).and_then(|sales| sales.checked_mul(2)).ok_or_else(|| String::from("a count past usize"))?;
        if acts != wanted {
            return Err(format!("{acts} acts applied, {wanted} wanted"));
        }

        let after = rolled_back(&url).await?;
        if after != before {
            return Err(format!("{} database transactions were rolled back in the run", after.saturating_sub(before)));
        }

        // The record of the wall, and the same commands run again in sequence, a batch at a time as they were sealed, on a second
        // database under the same wall keys.
        let record = Record::read(walls, &writer).await.map_err(shown)?;
        let rerun = lane.sharing().await?;
        let findings = record.check(&rerun.walls).await.map_err(shown)?;
        let stored = record.acts().len();
        println!("concurrent: {CALLERS} callers on one wall, {acts} acts applied, {stored} acts in the record, {} findings of the replay", findings.len());
        if !findings.is_empty() {
            return Err(format!("the replay differs: {findings:?}"));
        }
        let floor = wanted.checked_add(8).ok_or_else(|| String::from("a count past usize"))?;
        if stored < floor {
            return Err(format!("{stored} acts in the record, at least {floor} wanted"));
        }
        Ok(())
    })
}
