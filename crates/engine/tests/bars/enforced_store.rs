//! The database's own keys, attacked at the database door (founder-rulings.md#no-sql-and-strict-code, "2. c.": no row is built outside the engine, tests included, except one attack test per
//! database key, which writes a bad row only to assert the key refuses it and no row is added).
//!
//! Every wall below is set up by the engine's typed path only. Each test then writes one bad row with sea-query, in a
//! database transaction it rolls back, asserts the SQLSTATE of the refusal (23505 for a unique or primary key, 23503 for a
//! foreign key) and asserts that the table's row count is the count it had before.
//!
//! The keys `crates/engine/src/schema.rs` creates, 52, and the checks of step 9 that bind the block's entries, by step (the migrator's numbers). A primary key is a unique key.
//!
//! | Step | Table | Key | Kind | Columns |
//! | --- | --- | --- | --- | --- |
//! | 1 | units | `units_key` | primary | wall, id |
//! | 1 | units | `units_id_key` (the column's own unique) | unique | id |
//! | 2 | `unit_versions` | `unit_versions_key` | primary | wall, `unit_id`, version |
//! | 2 | `unit_versions` | `unit_versions_unit` | foreign to units | wall, `unit_id` |
//! | 3 | facts | `facts_key` | primary | wall, `tx_id`, line |
//! | 3 | facts | `facts_unit` | foreign to units | wall, `unit_id` |
//! | 4 | holdings | `holdings_key` | primary | wall, `tx_id`, line |
//! | 4 | holdings | `holdings_unit` | foreign to units | wall, `unit_id` |
//! | 5, 22 | triggers | `triggers_key` | primary | wall, id |
//! | 5, 22 | triggers | `triggers_ask_once` | unique | wall, `origin_id`, `custom_key`, `payload_hash`, `agent_id`, `action_id` |
//! | 6 | transactions | `transactions_key` | primary | wall, id |
//! | 6 | transactions | `transactions_trigger` | foreign to triggers | wall, `trigger_id` |
//! | 7 | paths | `paths_key` | primary | wall, `transaction_id`, line |
//! | 7 | paths | `paths_transaction` | foreign to transactions | wall, `transaction_id` |
//! | 9 | seal blocks | blocks key | primary | wall, sequence |
//! | 9 | seal blocks | blocks transaction once | unique | wall, `tx_id` |
//! | 9 | seal blocks | blocks transaction | foreign to transactions | wall, `tx_id` |
//! | 9 | seal blocks | `seal_blocks_<table>_whole` (one for each sealed table) | check | the table's count and root |
//! | 9 | seal blocks | `seal_blocks_<table>_count_positive` (one for each sealed table) | check | the table's count |
//! | 9 | seal blocks | `seal_blocks_any_entry` | check | every count |
//! | 12 | `fact_declarations` | its key | primary | wall, `tx_id`, line |
//! | 13 | `fact_declaration_ends` | `fact_declaration_ends_key` | primary | wall, `tx_id`, line |
//! | 13 | `fact_declaration_ends` | `fact_declaration_ends_once` | unique | wall, `ends_tx_id`, `ends_line` |
//! | 13 | `fact_declaration_ends` | `fact_declaration_ends_declaration` | foreign to `fact_declarations` | wall, `ends_tx_id`, `ends_line` |
//! | 14 | measures | its key | primary | wall, `tx_id`, line |
//! | 16 | `measure_ends` | `measure_ends_key` | primary | wall, `tx_id`, line |
//! | 16 | `measure_ends` | `measure_ends_once` | unique | wall, `ends_tx_id`, `ends_line` |
//! | 16 | `measure_ends` | `measure_ends_declaration` | foreign to measures | wall, `ends_tx_id`, `ends_line` |
//! | 17 | nodes | `nodes_key` | primary | wall, id |
//! | 19 | actions | `actions_key` | primary | wall, id |
//! | 19 | actions | `actions_once_per_node` | unique | wall, `node_id` |
//! | 19 | actions | `actions_trigger` | foreign to triggers | wall, `trigger_id` |
//! | 19 | actions | `actions_node` | foreign to nodes | wall, `node_id` |
//! | 20 | memberships | `memberships_key` | primary | wall, `transaction_id`, line |
//! | 20 | memberships | `memberships_once` | unique | wall, `transaction_id`, `node_id`, `member_tag`, `member_id` |
//! | 20 | memberships | `memberships_transaction` | foreign to transactions | wall, `transaction_id` |
//! | 20 | memberships | `memberships_node` | foreign to nodes | wall, `node_id` |
//! | 23 | `transaction_facts` | `transaction_facts_key` | primary | wall, `transaction_id`, `attribute_id` |
//! | 23 | `transaction_facts` | `transaction_facts_transaction` | foreign to transactions | wall, `transaction_id` |
//! | 24 | `node_versions` | `node_versions_key` | primary | wall, `node_id`, version |
//! | 24 | `node_versions` | `node_versions_head` | unique | wall, `node_id`, version, leaf |
//! | 24 | `node_versions` | `node_versions_node` | foreign to nodes | wall, `node_id` |
//! | 25 | `node_facts` | `node_facts_key` | primary | wall, `node_id`, version, `attribute_id` |
//! | 25 | `node_facts` | `node_facts_version` | foreign to `node_versions` | wall, `node_id`, version |
//! | 26 | `node_current` | `node_current_key` | primary | wall, `node_id` |
//! | 26 | `node_current` | `node_current_version` | foreign to `node_versions` | wall, `node_id`, version, leaf |
//! | 27, 28 | memberships | `memberships_member_record` | foreign to units | wall, `record_ref` |
//! | 27, 28 | memberships | `memberships_member_trigger` | foreign to triggers | wall, `trigger_ref` |
//! | 27, 28 | memberships | `memberships_member_action` | foreign to actions | wall, `action_ref` |
//! | 27, 28 | memberships | `memberships_member_transaction` | foreign to transactions | wall, `transaction_ref` |
//! | 27, 28 | memberships | `memberships_member_node` | foreign to nodes | wall, `node_ref` |
//! | 29 | `trigger_facts` | `trigger_facts_key` | primary | wall, `trigger_id`, `attribute_id` |
//! | 29 | `trigger_facts` | `trigger_facts_trigger` | foreign to triggers | wall, `trigger_id` |
//! | 30 | `action_facts` | action facts key | primary | wall, `action_id`, `attribute_id` |
//! | 30 | `action_facts` | action facts action | foreign to actions | wall, `action_id` |
//!
//! The engine writes no row into `transaction_facts`, `trigger_facts` or `action_facts` yet, so a primary key of those three is
//! attacked with two rows of one key in one statement, each naming a parent the engine wrote.

use crate::common::{Failure, Mounting as _, Lane, World, applied, ok, one, rows, run, triggers};
use action::fact::Row as ActionFactRow;
use store::action::fact::Column as ActionFactColumn;
use action::Row as ActionRow;
use store::action::Column as ActionColumn;
use engine::declaration::end::Ending;
use store::declaration::end::Ends;
use base::fact::FactType;
use engine::declaration::fact::{FactDeclaration, FactDeclarationRow, FactEndRow, StatedLimits};
use store::declaration::fact::FactDeclarationColumn;
use engine::declaration::measure::{MeasureEndRow, MeasureRow};
use store::declaration::measure::MeasureColumn;
use base::id::{self, Uuid};
use node::change::Change;
use store::node::change::Column as MembershipColumn;
use node::fact::{Ask, Decision};
use node::member::Atom;
use node::{Current as NodeCurrent, FactRow as NodeFactRow, Header as NodeHeader, VersionRow as NodeVersionRow};
use store::node::{Column as NodeColumn, CurrentColumn, FactColumn as NodeFactColumn, VersionColumn as NodeVersionColumn};
use base::id as attribute;
use record::fact::FactRow;
use store::record::fact::FactColumn;
use base::id as measure;
use record::start::Start;
use store::record::start::StartColumn;
use record::state::VersionRow;
use store::record::state::VersionColumn;
use record::value::HoldingRow;
use store::record::value::HoldingColumn;
use store::stored::{Cell, Kind, RowColumn, Stored};
use transaction::fact::Row as TransactionFactRow;
use store::transaction::fact::Column as TransactionFactColumn;
use transaction::path::Row as PathRow;
use store::transaction::path::Column as PathColumn;
use store::transaction::Column as TransactionColumn;
use trigger::fact::Row as TriggerFactRow;
use store::trigger::fact::Column as TriggerFactColumn;
use trigger::Row as TriggerRow;
use store::trigger::Column as TriggerColumn;
use engine::command::{Declare, End};
use engine::read::Read;
use engine::refusal::Refusal;
use engine::sealing::{BlockColumn, BlockConstraint, BlockRow};
use engine::bind::Param;
use engine::writer::Writer;
use sea_query::{Expr, Iden, PostgresQueryBuilder, Query};
use sqlx::postgres::PgPoolOptions;
use seal::table::Table as SealTable;
use transaction::Header;

/// The id a bad row names where no row of the wall has it.
fn missing() -> Cell {
    Cell::Id(id::issue())
}

/// A line, a round or a sequence no row of the staged wall has.
fn far() -> Cell {
    Cell::Int(1_000)
}

/// A leaf no row holds.
fn blank() -> Cell {
    Cell::Leaf([0; 32])
}

/// The kind of key a bad row meets.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Key {
    /// A primary key or a unique key: SQLSTATE 23505.
    Unique,
    /// A foreign key: SQLSTATE 23503.
    Reference,
    /// A check: SQLSTATE 23514.
    Check,
}

impl Key {
    const fn state(self) -> &'static str {
        match self {
            Self::Unique => "23505",
            Self::Reference => "23503",
            Self::Check => "23514",
        }
    }
}

/// A wall set up by the engine's typed path only: its declarations, two of them ended, two units, a change, a move of value
/// between the units and an approval, so every table the engine writes holds a row.
struct Staged {
    world: World,
    /// The wall's writer, held open while the attacks run: the rows the attacks read are its wall's.
    writer: Writer,
    lane: Lane,
}

async fn staged() -> Result<Staged, Failure> {
    let mut world = World::mounting();
    let (lane, writer) = one(&mut world).await?;
    let spare = FactDeclaration::parse(&attribute::issue().to_string(), &World::any_text())?;
    let fact = applied(
        writer.apply(world.declaring("declares what will end")?.declaring(Declare::Fact(spare))).await,
        "a fact declaration to end",
    )?;
    let spare_measure = measure::parse(&measure::issue().to_string())?;
    let held = applied(
        writer.apply(world.declaring("declares a measure to end")?.declaring(Declare::Measure(spare_measure))).await,
        "a measure declaration to end",
    )?;
    let ends = world
        .declaring("ends both")?
        .ending(End::Fact(Ending::parse(&fact.transaction().to_string(), 1)?))
        .ending(End::Measure(Ending::parse(&held.transaction().to_string(), 1)?));
    ok(writer.apply(ends).await, "the two declarations ended")?;
    let yes_no = attribute::issue();
    let limits = StatedLimits::yes_no(0, 1);
    let approving = FactDeclaration::parse(&yes_no.to_string(), &limits)?;
    ok(writer.apply(world.declaring("declares a yes or no")?.declaring(Declare::Fact(approving.clone()))).await, "a yes or no")?;
    let from = world.began(&writer, World::sides(true, true), 5, "a first unit").await?;
    let to = world.began(&writer, World::sides(true, true), 0, "a second unit").await?;
    ok(writer.apply(world.change(from, -1)?).await, "a change of value")?;
    ok(writer.apply(world.command("a move", vec![world.path(2, from, to)?, world.path(-2, to, from)?])?).await, "a move of value")?;
    let approval = approving.approve(Decision::Approved)?;
    let beginning = world.valued_start(World::sides(true, true))?.stating(world.active()?).stating(world.fact("a name")?);
    let approving_command = world.command("an approval", Vec::new())?.stating(Ask::from(approval)).starting(beginning);
    ok(writer.apply(approving_command).await, "an approval")?;
    Ok(Staged { world, writer, lane })
}

/// The first row of a table, read back through the typed path.
async fn first<S: store::stored::Reads>(stage: &Staged, table: impl Iden + 'static) -> Result<S, Failure>
where
    Refusal: From<S::Refusal>,
{
    rows::<S>(&stage.lane.walls, &stage.writer, table).await?.into_iter().next().ok_or_else(|| Failure::missing("row of the table", "the staged wall"))
}

/// `cells` with the cell of each named column replaced.
fn edited<S: Stored>(mut cells: Vec<Cell>, edits: &[(&str, Cell)]) -> Result<Vec<Cell>, Failure> {
    let names: Vec<String> = S::columns().iter().map(Iden::to_string).collect();
    for (name, cell) in edits {
        let at = names.iter().position(|column| column == name).ok_or_else(|| Failure::missing("column of the table", *name))?;
        let slot = cells.get_mut(at).ok_or_else(|| Failure::missing("cell of the row for the column", *name))?;
        *slot = cell.clone();
    }
    Ok(cells)
}

/// Write `bad` (one statement, one row for each item) through the test's own connection, outside the engine, as an attacker
/// would, in a database transaction that is rolled back; the key of `key`'s kind must refuse it with its SQLSTATE, read as the
/// engine reads it, and the table must hold the rows it held before.
async fn attack<S: Stored, T: Iden + Clone + 'static>(stage: &Staged, table: T, bad: Vec<Vec<Cell>>, key: Key, what: &str) -> Result<(), Failure> {
    let before = stage.lane.walls.count::<S>(&stage.writer, &Read::<S>::of()?).await?;
    let mut insert = Query::insert();
    let _into = insert.into_table(table).columns(S::columns().into_iter().map(sea_query::IntoIden::into_iden).chain([sea_query::IntoIden::into_iden(RowColumn::Tag)]));
    for cells in bad {
        // A row of an attack on the door carries a tag of its own, a wrong one: the checks of the database are what it meets.
        let mut values: Vec<Expr> = cells.into_iter().map(|cell| Expr::val(cell.value())).collect();
        values.push(Expr::val(Cell::Leaf([0; 32]).value()));
        let _valued = insert.values(values).map_err(|_mismatch| base::refusal::Refusal::StatementMismatch)?;
    }
    let (sql, values) = insert.build(PostgresQueryBuilder);
    let mut query = sqlx::query(engine::store::Prepared::checked(sql));
    for value in values.0 {
        query = Param::of(value)?.bind(query);
    }
    let pool = PgPoolOptions::new().max_connections(1).connect(&stage.lane.url).await?;
    let mut transaction = pool.begin().await?;
    let result = query.execute(&mut *transaction).await.map(|_sent| ()).map_err(Refusal::from);
    transaction.rollback().await?;
    pool.close().await;
    let want = Refusal::state(key.clone().state())?;
    match (key.clone(), result) {
        (Key::Unique, Err(Refusal::UniqueViolation(found))) | (Key::Reference, Err(Refusal::ForeignKeyViolation(found)))
        | (Key::Check, Err(Refusal::CheckViolation(found))) if found == want => {}
        (_, other) => return Err(Failure::unequal("the SQLSTATE the store refuses with", key.state(), &other).within(what)),
    }
    let after = stage.lane.walls.count::<S>(&stage.writer, &Read::<S>::of()?).await?;
    if after == before { Ok(()) } else { Err(Failure::unequal("the rows after the refusal", &before, &after).within(what)) }
}

/// Attack with the first row of the table, `edits` applied to its cells.
async fn refuses<S: store::stored::Reads, T: Iden + Clone + 'static>(stage: &Staged, table: T, edits: &[(&str, Cell)], key: Key, what: &str) -> Result<(), Failure>
where
    Refusal: From<S::Refusal>,
{
    let source: S = first::<S>(stage, table.clone()).await?;
    let cells = edited::<S>(source.cells()?, edits)?;
    attack::<S, T>(stage, table, vec![cells], key, what).await
}

/// A node no action names: a grant node of the founding act.
async fn node_without_action(stage: &Staged) -> Result<Uuid, Failure> {
    let actions: Vec<ActionRow<base::mark::Read>> = rows(&stage.lane.walls, &stage.writer, ActionColumn::Table).await?;
    let nodes: Vec<node::Header<base::mark::Read>> = rows(&stage.lane.walls, &stage.writer, store::node::Column::Table).await?;
    nodes
        .iter()
        .map(node::Header::id)
        .find(|node| !actions.iter().any(|action| action.node() == *node))
        .ok_or_else(|| Failure::missing("node with no action", "the staged wall"))
}

/// The id of the first transaction, which a row of an empty fact table names.
async fn parent_transaction(stage: &Staged) -> Result<Uuid, Failure> {
    Ok(first::<Header<engine::cause::Cause, base::mark::Read>>(stage, TransactionColumn::Table).await?.id())
}

/// The id of the first trigger, which a row of an empty fact table names.
async fn parent_trigger(stage: &Staged) -> Result<Uuid, Failure> {
    triggers(&stage.lane.walls, &stage.writer).await?.first().map(trigger::Trigger::id).ok_or_else(|| Failure::missing("trigger", "the staged wall"))
}

/// The id of the first action, which a row of an empty fact table names.
async fn parent_action(stage: &Staged) -> Result<Uuid, Failure> {
    Ok(first::<ActionRow<base::mark::Read>>(stage, ActionColumn::Table).await?.id())
}

/// A row of a fact table that names `parent`: the wall, the parent, the attribute, a known type and a value.
fn fact_cells(stage: &Staged, parent: Uuid) -> Vec<Cell> {
    vec![
        Cell::Id(stage.world.wall),
        Cell::Id(parent),
        Cell::Id(stage.world.attribute),
        Cell::Int(FactType::YesNo.number()),
        Cell::Bytes(vec![1]),
    ]
}

// ---- units ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second unit row of one wall and id meets `units_key`.
#[test]
fn enforced_store_units_key_refuses_a_second_row_of_one_wall_and_id() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<Start<base::mark::Read>, _>(&stage, StartColumn::Table, &[], Key::Unique, "units_key").await
    })
}

/// The database door under founder-rulings.md#atoms-and-units (a unit's id is unique per wall, a5aa04d1): the same unit id in another
/// wall is admitted by the key, which is (wall, unit); a second row of one wall and id is refused (the test above).
#[test]
fn enforced_store_units_key_admits_the_same_id_in_another_wall() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        let source: Start<base::mark::Read> = first::<Start<base::mark::Read>>(&stage, StartColumn::Table).await?;
        let cells = edited::<Start<base::mark::Read>>(source.cells()?, &[("wall", missing())])?;
        let before = stage.lane.walls.count::<Start<base::mark::Read>>(&stage.writer, &Read::<Start<base::mark::Read>>::of()?).await?;
        let mut insert = Query::insert();
        let _into = insert.into_table(StartColumn::Table).columns(Start::<base::mark::Read>::columns().into_iter().map(sea_query::IntoIden::into_iden).chain([sea_query::IntoIden::into_iden(RowColumn::Tag)]));
        let mut values: Vec<Expr> = cells.into_iter().map(|cell| Expr::val(cell.value())).collect();
        values.push(Expr::val(Cell::Leaf([0; 32]).value()));
        let _valued = insert.values(values).map_err(|_mismatch| base::refusal::Refusal::StatementMismatch)?;
        let (sql, bound) = insert.build(PostgresQueryBuilder);
        let mut query = sqlx::query(engine::store::Prepared::checked(sql));
        for value in bound.0 {
            query = Param::of(value)?.bind(query);
        }
        let pool = PgPoolOptions::new().max_connections(1).connect(&stage.lane.url).await?;
        let mut transaction = pool.begin().await?;
        let result = query.execute(&mut *transaction).await.map(|_sent| ()).map_err(Refusal::from);
        transaction.rollback().await?;
        pool.close().await;
        let after = stage.lane.walls.count::<Start<base::mark::Read>>(&stage.writer, &Read::<Start<base::mark::Read>>::of()?).await?;
        match result {
            Ok(()) if after == before => Ok(()),
            other => Err(Failure::unequal("the same unit id in another wall, admitted by the key (wall, unit), with the table's rows as they were", &before, &(other, after))),
        }
    })
}

// ---- unit_versions ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second version row of one unit and version meets `unit_versions_key`.
#[test]
fn enforced_store_unit_versions_key_refuses_a_second_row_of_one_unit_and_version() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<VersionRow<base::mark::Read>, _>(&stage, VersionColumn::Table, &[], Key::Unique, "unit_versions_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a version of a unit no row started meets `unit_versions_unit`.
#[test]
fn enforced_store_unit_versions_unit_refuses_a_version_of_a_unit_with_no_start() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<VersionRow<base::mark::Read>, _>(&stage, VersionColumn::Table, &[("unit_id", missing())], Key::Reference, "unit_versions_unit").await
    })
}

// ---- facts ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second fact row of one transaction and line meets `facts_key`.
#[test]
fn enforced_store_facts_key_refuses_a_second_row_of_one_transaction_and_line() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<FactRow<base::mark::Read>, _>(&stage, FactColumn::Table, &[], Key::Unique, "facts_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a fact of a unit no row started meets `facts_unit`.
#[test]
fn enforced_store_facts_unit_refuses_a_fact_of_a_unit_with_no_start() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<FactRow<base::mark::Read>, _>(&stage, FactColumn::Table, &[("unit_id", missing()), ("line", far())], Key::Reference, "facts_unit").await
    })
}

// ---- holdings ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second holding row of one transaction and line meets `holdings_key`.
#[test]
fn enforced_store_holdings_key_refuses_a_second_row_of_one_transaction_and_line() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<HoldingRow<base::mark::Read>, _>(&stage, HoldingColumn::Table, &[], Key::Unique, "holdings_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a holding of a unit no row started meets `holdings_unit`.
#[test]
fn enforced_store_holdings_unit_refuses_a_holding_of_a_unit_with_no_start() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<HoldingRow<base::mark::Read>, _>(&stage, HoldingColumn::Table, &[("unit_id", missing()), ("line", far())], Key::Reference, "holdings_unit")
            .await
    })
}

// ---- triggers ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second trigger row of one wall and id meets `triggers_key`.
#[test]
fn enforced_store_triggers_key_refuses_a_second_row_of_one_wall_and_id() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<TriggerRow<'_, base::mark::Read>, _>(&stage, TriggerColumn::Table, &[], Key::Unique, "triggers_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: the same ask under a new trigger id meets `triggers_ask_once`.
#[test]
fn enforced_store_triggers_ask_once_refuses_the_same_ask_under_another_trigger_id() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<TriggerRow<'_, base::mark::Read>, _>(&stage, TriggerColumn::Table, &[("id", missing())], Key::Unique, "triggers_ask_once").await
    })
}

// ---- transactions ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second transaction row of one wall and id meets `transactions_key`.
#[test]
fn enforced_store_transactions_key_refuses_a_second_row_of_one_wall_and_id() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<Header<engine::cause::Cause, base::mark::Read>, _>(&stage, TransactionColumn::Table, &[], Key::Unique, "transactions_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a transaction of a trigger no row holds meets `transactions_trigger`.
#[test]
fn enforced_store_transactions_trigger_refuses_a_transaction_of_a_trigger_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<Header<engine::cause::Cause, base::mark::Read>, _>(&stage, TransactionColumn::Table, &[("trigger_id", missing()), ("id", missing())], Key::Reference, "transactions_trigger")
            .await
    })
}

// ---- paths ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second path row of one transaction and line meets `paths_key`.
#[test]
fn enforced_store_paths_key_refuses_a_second_row_of_one_transaction_and_line() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<PathRow<'_, base::mark::Read>, _>(&stage, PathColumn::Table, &[], Key::Unique, "paths_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a path of a transaction no row holds meets `paths_transaction`.
#[test]
fn enforced_store_paths_transaction_refuses_a_path_of_a_transaction_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<PathRow<'_, base::mark::Read>, _>(&stage, PathColumn::Table, &[("transaction_id", missing())], Key::Reference, "paths_transaction").await
    })
}

// ---- seal blocks ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second block row of one wall and sequence meets the blocks' key.
#[test]
fn enforced_store_blocks_key_refuses_a_second_row_of_one_wall_and_sequence() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<BlockRow<base::mark::Read>, _>(&stage, BlockColumn::Table, &[], Key::Unique, "blocks key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second block of one transaction meets the blocks' transaction-once key.
#[test]
fn enforced_store_blocks_transaction_once_refuses_a_second_block_of_one_transaction() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<BlockRow<base::mark::Read>, _>(&stage, BlockColumn::Table, &[("sequence", far()), ("previous", blank())], Key::Unique, "blocks transaction once")
            .await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a block of a transaction no row holds meets the blocks' transaction key.
#[test]
fn enforced_store_blocks_transaction_refuses_a_block_of_a_transaction_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        let edits = [("tx_id", missing()), ("sequence", far()), ("previous", blank())];
        refuses::<BlockRow<base::mark::Read>, _>(&stage, BlockColumn::Table, &edits, Key::Reference, "blocks transaction").await
    })
}

/// The names of the columns that hold the count and the root of `table`.
fn entry_columns(table: SealTable) -> [String; 2] {
    [Iden::to_string(&BlockColumn::Count(table.clone())), Iden::to_string(&BlockColumn::Root(table))]
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a block holding the count of a table and no root of it meets
/// `seal_blocks_<table>_whole`.
#[test]
fn enforced_store_blocks_whole_refuses_a_count_with_no_root() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        let [count, root] = entry_columns(SealTable::Transactions);
        let edits = [("sequence", far()), ("previous", blank()), (count.as_str(), Cell::Int(1)), (root.as_str(), Cell::Absent(Kind::Leaf))];
        let what = Iden::to_string(&BlockConstraint::EntryWhole(SealTable::Transactions));
        refuses::<BlockRow<base::mark::Read>, _>(&stage, BlockColumn::Table, &edits, Key::Check, &what).await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a block holding a count below 1 for a table meets
/// `seal_blocks_<table>_count_positive`.
#[test]
fn enforced_store_blocks_count_positive_refuses_a_count_below_one() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        let [count, root] = entry_columns(SealTable::Transactions);
        let edits = [("sequence", far()), ("previous", blank()), (count.as_str(), Cell::Int(0)), (root.as_str(), blank())];
        let what = Iden::to_string(&BlockConstraint::CountPositive(SealTable::Transactions));
        refuses::<BlockRow<base::mark::Read>, _>(&stage, BlockColumn::Table, &edits, Key::Check, &what).await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a block holding no count and no root for any table meets
/// `seal_blocks_any_entry`.
#[test]
fn enforced_store_blocks_any_entry_refuses_a_block_with_no_entry() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        let mut edits: Vec<(String, Cell)> = vec![(String::from("sequence"), far()), (String::from("previous"), blank())];
        for sealed in SealTable::each() {
            let [count, root] = entry_columns(sealed);
            edits.push((count, Cell::Absent(Kind::Int)));
            edits.push((root, Cell::Absent(Kind::Leaf)));
        }
        let named: Vec<(&str, Cell)> = edits.iter().map(|(column, cell)| (column.as_str(), cell.clone())).collect();
        let what = Iden::to_string(&BlockConstraint::AnyEntry);
        refuses::<BlockRow<base::mark::Read>, _>(&stage, BlockColumn::Table, &named, Key::Check, &what).await
    })
}

// ---- declarations ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second fact declaration of one transaction and line meets its key.
#[test]
fn enforced_store_fact_declarations_key_refuses_a_second_row_of_one_transaction_and_line() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<FactDeclarationRow<base::mark::Read>, _>(&stage, FactDeclarationColumn::Table, &[], Key::Unique, "fact_declarations key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second end row of one transaction and line meets `fact_declaration_ends_key`.
#[test]
fn enforced_store_fact_declaration_ends_key_refuses_a_second_row_of_one_transaction_and_line() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<FactEndRow<base::mark::Read>, _>(&stage, Ends::Fact, &[], Key::Unique, "fact_declaration_ends_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second end of one declaration meets `fact_declaration_ends_once`.
#[test]
fn enforced_store_fact_declaration_ends_once_refuses_a_second_end_of_one_declaration() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<FactEndRow<base::mark::Read>, _>(&stage, Ends::Fact, &[("line", far())], Key::Unique, "fact_declaration_ends_once").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: an end of a declaration no row holds meets `fact_declaration_ends_declaration`.
#[test]
fn enforced_store_fact_declaration_ends_declaration_refuses_an_end_of_a_declaration_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        let edits = [("ends_tx_id", missing()), ("line", far())];
        refuses::<FactEndRow<base::mark::Read>, _>(&stage, Ends::Fact, &edits, Key::Reference, "fact_declaration_ends_declaration").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second measure declaration of one transaction and line meets its key.
#[test]
fn enforced_store_measures_key_refuses_a_second_row_of_one_transaction_and_line() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<MeasureRow<base::mark::Read>, _>(&stage, MeasureColumn::Table, &[], Key::Unique, "measures key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second end row of one transaction and line meets `measure_ends_key`.
#[test]
fn enforced_store_measure_ends_key_refuses_a_second_row_of_one_transaction_and_line() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<MeasureEndRow<base::mark::Read>, _>(&stage, Ends::Measure, &[], Key::Unique, "measure_ends_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second end of one measure declaration meets `measure_ends_once`.
#[test]
fn enforced_store_measure_ends_once_refuses_a_second_end_of_one_declaration() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<MeasureEndRow<base::mark::Read>, _>(&stage, Ends::Measure, &[("line", far())], Key::Unique, "measure_ends_once").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: an end of a measure declaration no row holds meets `measure_ends_declaration`.
#[test]
fn enforced_store_measure_ends_declaration_refuses_an_end_of_a_declaration_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        let edits = [("ends_tx_id", missing()), ("line", far())];
        refuses::<MeasureEndRow<base::mark::Read>, _>(&stage, Ends::Measure, &edits, Key::Reference, "measure_ends_declaration").await
    })
}

// ---- nodes ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second node row of one wall and id meets `nodes_key`.
#[test]
fn enforced_store_nodes_key_refuses_a_second_row_of_one_wall_and_id() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<NodeHeader<base::mark::Read>, _>(&stage, NodeColumn::Table, &[], Key::Unique, "nodes_key").await
    })
}

// ---- actions ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second action row of one wall and id meets `actions_key`.
#[test]
fn enforced_store_actions_key_refuses_a_second_row_of_one_wall_and_id() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<ActionRow<base::mark::Read>, _>(&stage, ActionColumn::Table, &[], Key::Unique, "actions_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second action of one node meets `actions_once_per_node` (one operation is one act, design.md 4.2).
#[test]
fn enforced_store_actions_once_per_node_refuses_a_second_action_of_one_node() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<ActionRow<base::mark::Read>, _>(&stage, ActionColumn::Table, &[("id", missing())], Key::Unique, "actions_once_per_node").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: an action of a trigger no row holds meets `actions_trigger`.
#[test]
fn enforced_store_actions_trigger_refuses_an_action_of_a_trigger_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        // The copy names a node no action holds yet (a grant node), so only the trigger it names is missing: one operation is one
        // act, a second action of a node meets actions_once_per_node first.
        let edits = [("trigger_id", missing()), ("id", missing()), ("node_id", Cell::Id(node_without_action(&stage).await?))];
        refuses::<ActionRow<base::mark::Read>, _>(&stage, ActionColumn::Table, &edits, Key::Reference, "actions_trigger").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: an action of a node no row holds meets `actions_node`.
#[test]
fn enforced_store_actions_node_refuses_an_action_of_a_node_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<ActionRow<base::mark::Read>, _>(&stage, ActionColumn::Table, &[("node_id", missing()), ("id", missing())], Key::Reference, "actions_node").await
    })
}

// ---- memberships ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second membership row of one transaction and line meets `memberships_key`.
#[test]
fn enforced_store_memberships_key_refuses_a_second_row_of_one_transaction_and_line() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<Change<base::mark::Read>, _>(&stage, MembershipColumn::Table, &[], Key::Unique, "memberships_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: the same member of the same node twice in one transaction meets `memberships_once`.
#[test]
fn enforced_store_memberships_once_refuses_one_member_of_one_node_twice_in_a_transaction() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<Change<base::mark::Read>, _>(&stage, MembershipColumn::Table, &[("line", far())], Key::Unique, "memberships_once").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a membership of a transaction no row holds meets `memberships_transaction`.
#[test]
fn enforced_store_memberships_transaction_refuses_a_membership_of_a_transaction_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<Change<base::mark::Read>, _>(&stage, MembershipColumn::Table, &[("transaction_id", missing()), ("place", far()), ("sequence", far())], Key::Reference, "memberships_transaction").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a membership of a node no row holds meets `memberships_node`.
#[test]
fn enforced_store_memberships_node_refuses_a_membership_of_a_node_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<Change<base::mark::Read>, _>(&stage, MembershipColumn::Table, &[("node_id", missing()), ("line", far())], Key::Reference, "memberships_node").await
    })
}

/// A membership that names a member of `atom` no table of that atom holds: the reference column computed from the member's
/// tag and id is held to the table of the atom (the reference columns of design.md section 3).
async fn member_missing(atom: Atom, key: &str) -> Result<(), Failure> {
    let stage = staged().await?;
    // Exactly one reference column is set: the atom's own, to an id no table holds, the other four absent.
    let mut named: Vec<(String, Cell)> = Vec::new();
    for each in [Atom::Record, Atom::Trigger, Atom::Action, Atom::Transaction, Atom::Node] {
        let column = Iden::to_string(&MembershipColumn::Reference(each.clone()));
        named.push((column, if each == atom { missing() } else { Cell::Absent(Kind::Id) }));
    }
    named.push((String::from("line"), far()));
    named.push((String::from("place"), far()));
    let edits: Vec<(&str, Cell)> = named.iter().map(|(column, cell)| (column.as_str(), cell.clone())).collect();
    refuses::<Change<base::mark::Read>, _>(&stage, MembershipColumn::Table, &edits, Key::Reference, key).await
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a member that is a unit no row started meets `memberships_member_record`.
#[test]
fn enforced_store_memberships_member_record_refuses_a_member_unit_that_is_not_stored() -> Result<(), Failure> {
    run(member_missing(Atom::Record, "memberships_member_record"))
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a member that is a trigger no row holds meets `memberships_member_trigger`.
#[test]
fn enforced_store_memberships_member_trigger_refuses_a_member_trigger_that_is_not_stored() -> Result<(), Failure> {
    run(member_missing(Atom::Trigger, "memberships_member_trigger"))
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a member that is an action no row holds meets `memberships_member_action`.
#[test]
fn enforced_store_memberships_member_action_refuses_a_member_action_that_is_not_stored() -> Result<(), Failure> {
    run(member_missing(Atom::Action, "memberships_member_action"))
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a member that is a transaction no row holds meets `memberships_member_transaction`.
#[test]
fn enforced_store_memberships_member_transaction_refuses_a_member_transaction_that_is_not_stored() -> Result<(), Failure> {
    run(member_missing(Atom::Transaction, "memberships_member_transaction"))
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a member that is a node no row holds meets `memberships_member_node`.
#[test]
fn enforced_store_memberships_member_node_refuses_a_member_node_that_is_not_stored() -> Result<(), Failure> {
    run(member_missing(Atom::Node, "memberships_member_node"))
}

// ---- transaction facts (the engine writes none yet) ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: two transaction facts of one transaction and attribute in one statement meet `transaction_facts_key`.
#[test]
fn enforced_store_transaction_facts_key_refuses_two_rows_of_one_transaction_and_attribute() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        let row = fact_cells(&stage, parent_transaction(&stage).await?);
        attack::<TransactionFactRow<'_>, _>(&stage, TransactionFactColumn::Table, vec![row.clone(), row], Key::Unique, "transaction_facts_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a transaction fact of a transaction no row holds meets `transaction_facts_transaction`.
#[test]
fn enforced_store_transaction_facts_transaction_refuses_a_fact_of_a_transaction_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        let row = fact_cells(&stage, id::issue());
        attack::<TransactionFactRow<'_>, _>(&stage, TransactionFactColumn::Table, vec![row], Key::Reference, "transaction_facts_transaction").await
    })
}

// ---- node versions, facts and current ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second version row of one node and version meets `node_versions_key`;
/// the same row meets `node_versions_head`, whose columns (wall, `node_id`, version, leaf) hold the key's, so no row meets the head alone.
#[test]
fn enforced_store_node_versions_key_refuses_a_second_row_of_one_node_and_version() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<NodeVersionRow<base::mark::Read>, _>(&stage, NodeVersionColumn::Table, &[], Key::Unique, "node_versions_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a version of a node no row holds meets `node_versions_node`.
#[test]
fn enforced_store_node_versions_node_refuses_a_version_of_a_node_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<NodeVersionRow<base::mark::Read>, _>(&stage, NodeVersionColumn::Table, &[("node_id", missing())], Key::Reference, "node_versions_node").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second node fact of one node, version and attribute meets `node_facts_key`.
#[test]
fn enforced_store_node_facts_key_refuses_a_second_row_of_one_node_version_and_attribute() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<NodeFactRow<base::mark::Read>, _>(&stage, NodeFactColumn::Table, &[], Key::Unique, "node_facts_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a node fact of a version no row holds meets `node_facts_version`.
#[test]
fn enforced_store_node_facts_version_refuses_a_fact_of_a_version_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<NodeFactRow<base::mark::Read>, _>(&stage, NodeFactColumn::Table, &[("version", far())], Key::Reference, "node_facts_version").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a second current row of one node meets `node_current_key`.
#[test]
fn enforced_store_node_current_key_refuses_a_second_row_of_one_node() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<NodeCurrent<base::mark::Read>, _>(&stage, CurrentColumn::Table, &[], Key::Unique, "node_current_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a current row naming a version no row holds meets `node_current_version`.
#[test]
fn enforced_store_node_current_version_refuses_a_current_row_of_a_version_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        refuses::<NodeCurrent<base::mark::Read>, _>(&stage, CurrentColumn::Table, &[("node_id", missing())], Key::Reference, "node_current_version").await
    })
}

// ---- trigger facts and action facts (the engine writes none yet) ----

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: two trigger facts of one trigger and attribute in one statement meet `trigger_facts_key`.
#[test]
fn enforced_store_trigger_facts_key_refuses_two_rows_of_one_trigger_and_attribute() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        let row = fact_cells(&stage, parent_trigger(&stage).await?);
        attack::<TriggerFactRow<'_>, _>(&stage, TriggerFactColumn::Table, vec![row.clone(), row], Key::Unique, "trigger_facts_key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: a trigger fact of a trigger no row holds meets `trigger_facts_trigger`.
#[test]
fn enforced_store_trigger_facts_trigger_refuses_a_fact_of_a_trigger_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        let row = fact_cells(&stage, id::issue());
        attack::<TriggerFactRow<'_>, _>(&stage, TriggerFactColumn::Table, vec![row], Key::Reference, "trigger_facts_trigger").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: two action facts of one action and attribute in one statement meet the action facts' key.
#[test]
fn enforced_store_action_facts_key_refuses_two_rows_of_one_action_and_attribute() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        let row = fact_cells(&stage, parent_action(&stage).await?);
        attack::<ActionFactRow<'_>, _>(&stage, ActionFactColumn::Table, vec![row.clone(), row], Key::Unique, "action facts key").await
    })
}

/// An attack on the database door under founder-rulings.md#no-sql-and-strict-code: an action fact of an action no row holds meets the action facts' action key.
#[test]
fn enforced_store_action_facts_action_refuses_a_fact_of_an_action_that_is_not_stored() -> Result<(), Failure> {
    run(async {
        let stage = staged().await?;
        let row = fact_cells(&stage, id::issue());
        attack::<ActionFactRow<'_>, _>(&stage, ActionFactColumn::Table, vec![row], Key::Reference, "action facts action").await
    })
}
