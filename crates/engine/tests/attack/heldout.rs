//! Adversarial (2026-11-14), wave 2: a row of any table whose tag fails, a transaction's header, a holding, a node's current row,
//! a path of the wall's root and a repeat among them, neither stops the wall from opening nor is passed over: what it touches is
//! held out and named (design.md E4 and section 11). The attacker holds the master login and gives a row another row's tag.

use crate::common::{Mounting as _, Lane, World, denied, ok, one, recorded, rows, run, unsigned};
use crate::tamper::Attacker;
use support::failure::Failure;
use base::id::Uuid;
use engine::cause::{Cause, Held};
use engine::command::Starting;
use engine::sealing::held::HeldUnit;
use engine::walls::Walls;
use engine::wall_path::{PathColumn as WallPathColumn, PathRow as WallPathRow};
use engine::writer::{Clock, Writer};
use node::Current as NodeCurrent;
use node::link::Beginning;
use record::refusal::Refusal as RecordRefusal;
use record::value::HoldingRow;
use sea_query::{Condition, Expr, ExprTrait, PostgresQueryBuilder, Query};
use engine::bind::Param;
use engine::repeat::{RepeatColumn, RepeatRow};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use store::node::CurrentColumn as NodeCurrentColumn;
use store::record::value::HoldingColumn;
use store::stored::{Cell, RowColumn, Stored};
use store::transaction::Column as TransactionColumn;
use transaction::Header;

/// The row of `S` whose cells are `target` given the tag of the row whose cells are `donor`, outside the engine.
async fn swap_tag<S: Stored>(lane: &Lane, target: &[Cell], donor: &[Cell]) -> Result<(), Failure> {
    let tag = Attacker::connect(&lane.url).await?.tag_of::<S>(donor).await?;
    let table = S::table().get_table_name().cloned().ok_or_else(|| Failure::missing("name of the unit's table", "its create statement"))?;
    let mut condition = Condition::all();
    for (column, cell) in S::columns().into_iter().zip(target) {
        condition = match cell {
            Cell::Absent(_) => condition.add(Expr::col(column).is_null()),
            Cell::Id(_) | Cell::Time(_) | Cell::Int(_) | Cell::Flag(_) | Cell::Text(_) | Cell::Bytes(_) | Cell::Leaf(_) => {
                condition.add(Expr::col(column).eq(Expr::val(cell.clone().value())))
            }
        };
    }
    let (sql, values) = Query::update().table(table).value(RowColumn::Tag, Expr::val(tag.value())).cond_where(condition).build(PostgresQueryBuilder);
    let pool = PgPoolOptions::new().max_connections(1).connect(&lane.url).await?;
    let mut query = sqlx::query(engine::store::Prepared::checked(sql));
    for value in values.0 {
        query = Param::of(value)?.bind(query);
    }
    match query.execute(&pool).await?.rows_affected() {
        1 => Ok(()),
        touched => Err(Failure::unequal("the rows the new tag touched", &1_i32, &touched)),
    }
}

/// Two rows of `S` among `held` by `pick`: the target and the donor of its tag.
fn two<S: Stored>(held: &[S], pick: impl Fn(&S) -> bool) -> Result<(Vec<Cell>, Vec<Cell>), Failure> {
    let target = held.iter().find(|row| pick(row)).ok_or_else(|| Failure::missing("row to attack among these many", &held.len()))?;
    let donor = held.iter().find(|row| !pick(row)).ok_or_else(|| Failure::missing("other row to take a tag from among these many", &held.len()))?;
    Ok((target.cells()?, donor.cells()?))
}

/// The wall of `header` opened by a second engine, as a restart opens it: it must open, and what it holds out is given back.
async fn reopened(lane: &Lane, header: &Header<Cause, base::mark::Read>) -> Result<(Walls, Writer, Vec<HeldUnit>), Failure> {
    let keys: Arc<dyn engine::keys::KeyService> = lane.keys.clone();
    let engine = Walls::connect(&lane.url, 4, keys, unsigned()).await?;
    let again = engine.open(header, Clock::System).await.map_err(|refused| Failure::from(refused).within("FAULT: the wall did not open"))?;
    let held = again.held().await?;
    Ok((engine, again, held))
}

/// `unit` is held out and named by `act`.
fn names(held: &[HeldUnit], unit: Uuid, act: Uuid, what: &str) -> Result<(), Failure> {
    if held.iter().any(|named| named.unit() == unit && named.act() == act) {
        Ok(())
    } else {
        Err(Failure::unequal("FAULT: the unit held out and the act that names it", &(unit, act), held).within(what))
    }
}

async fn funded(world: &World, writer: &Writer) -> Result<Starting, Failure> {
    let a = world.valued_starting(World::sides(false, true))?;
    ok(writer.apply(world.starts(&a)?).await, "a is started")?;
    ok(writer.apply(world.change(a.unit(), 100)?).await, "a holds 100")?;
    Ok(a)
}

#[test]
fn enforced_a_transaction_header_whose_tag_fails_does_not_stop_the_wall_and_its_units_are_held_out() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let a = funded(&world, &writer).await?;
        let header = recorded(&lane.walls, &writer).await?;
        let headers: Vec<Header<Cause, base::mark::Read>> = rows(&lane.walls, &writer, TransactionColumn::Table).await?;
        let last = headers.iter().max_by_key(|header| header.time()).ok_or_else(|| Failure::missing("header", &headers))?.id();
        let (target, donor) = two(&headers, |header| header.id() == last)?;
        swap_tag::<Header<Cause, base::mark::Lent>>(&lane, &target, &donor).await?;
        let (_engine, again, held) = reopened(&lane, &header).await?;
        names(&held, a.unit(), last, "a header whose tag fails")?;
        denied(again.apply(world.change(a.unit(), 1)?).await, &Cause::Held(Held::UnitHeldOut), "a command on the held unit")?;
        ok(again.apply(world.starts(&world.valued_starting(World::sides(true, true))?)?).await, "the rest of the wall writes")
    })
}

#[test]
fn enforced_a_holding_row_whose_tag_fails_holds_out_its_unit_by_its_transaction() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let a = funded(&world, &writer).await?;
        let header = recorded(&lane.walls, &writer).await?;
        let held_rows: Vec<HoldingRow<base::mark::Read>> = rows(&lane.walls, &writer, HoldingColumn::Table).await?;
        let act = held_rows.iter().find(|row| row.unit() == a.unit()).ok_or_else(|| Failure::missing("holding of this unit", &a.unit()))?.tx();
        let (target, donor) = two(&held_rows, |row| row.unit() == a.unit())?;
        swap_tag::<HoldingRow>(&lane, &target, &donor).await?;
        let (_engine, _again, held) = reopened(&lane, &header).await?;
        names(&held, a.unit(), act, "a holding row whose tag fails")
    })
}

#[test]
fn enforced_a_nodes_current_row_whose_tag_fails_holds_out_its_node() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let a = funded(&world, &writer).await?;
        let header = recorded(&lane.walls, &writer).await?;
        let begins = world.command("a node", Vec::new())?;
        let node = Beginning::by(world.wall, begins.transaction(), 0, &a, crate::common::node_under()?)?.stating(crate::common::node_open()?);
        ok(writer.apply(begins.beginning(node.clone())).await, "a node begun")?;
        let current: Vec<NodeCurrent<base::mark::Read>> = rows(&lane.walls, &writer, NodeCurrentColumn::Table).await?;
        let act = current.iter().find(|row| row.node() == node.id()).ok_or_else(|| Failure::missing("current row of this node", &node.id()))?.tx();
        let (target, donor) = two(&current, |row| row.node() == node.id())?;
        swap_tag::<NodeCurrent>(&lane, &target, &donor).await?;
        let (_engine, _again, held) = reopened(&lane, &header).await?;
        names(&held, node.id(), act, "a node's current row whose tag fails")
    })
}

#[test]
fn enforced_a_path_of_the_wall_root_whose_tag_fails_holds_out_the_units_it_stands_for() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let a = funded(&world, &writer).await?;
        let header = recorded(&lane.walls, &writer).await?;
        let paths: Vec<WallPathRow<base::mark::Read>> = rows(&lane.walls, &writer, WallPathColumn::Table).await?;
        let mine = |row: &WallPathRow<base::mark::Read>| row.node().0 == 0 && row.node().1 == a.unit().as_u128();
        let act = paths.iter().filter(|row| mine(row)).map(WallPathRow::tx).next_back().ok_or_else(|| Failure::missing("leaf of this unit in the wall's root", &a.unit()))?;
        let (target, donor) = two(&paths, |row| mine(row) && row.tx() == act)?;
        swap_tag::<WallPathRow>(&lane, &target, &donor).await?;
        let (_engine, _again, held) = reopened(&lane, &header).await?;
        names(&held, a.unit(), act, "a path of the wall's root whose tag fails")
    })
}

#[test]
fn enforced_a_repeat_whose_tag_fails_holds_out_the_units_its_command_touches() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let a = funded(&world, &writer).await?;
        let header = recorded(&lane.walls, &writer).await?;
        let payee = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&payee)?).await, "a payee")?;
        for attempt in ["more than a holds", "more than a holds, again", "more than a holds, a third time"] {
            denied(writer.apply(world.command(attempt, vec![world.path(500, a.unit(), payee.unit())?])?).await, &Cause::Record(RecordRefusal::HoldingBelowZero), attempt)?;
        }
        let repeats: Vec<RepeatRow<base::mark::Read>> = rows(&lane.walls, &writer, RepeatColumn::Table).await?;
        let first = repeats.first().ok_or_else(|| Failure::missing("repeat written", &repeats))?.trigger();
        let (target, donor) = two(&repeats, |row| row.trigger() == first)?;
        swap_tag::<RepeatRow>(&lane, &target, &donor).await?;
        let (_engine, _again, held) = reopened(&lane, &header).await?;
        names(&held, a.unit(), first, "a repeat whose tag fails")
    })
}
