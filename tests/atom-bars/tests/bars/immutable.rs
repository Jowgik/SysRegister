//! Immutable (bar 1) for the trigger, action and node atoms: a row changed outside the engine is named by the seal as its
//! commit's table. The engine's own seal checks change a transaction, a fact, a holding and a version, and remove a
//! membership; these are the rows they leave out. A later act adding its rows and changing none before it is
//! crates/engine/tests/bars/act.rs (the store builds only inserts and selects).

use crate::common::{Lane, Tamper, World, acts, applied, id_is, ok, one, run, shown};
use engine::writer::Writer;
use store::action::Column as ActionColumn;
use node::fact::Decision;
use store::node::{FactColumn as NodeFactColumn, VersionColumn as NodeVersionColumn};
use sea_query::{Expr, ExprTrait, Query};
use seal::publish::Publication;
use seal::table::Table as SealTable;
use seal::verify::Finding;
use store::trigger::Column as TriggerColumn;
use base::id;
use store::stored::Cell;
use base::time;

/// The seal must name a row of `table` changed, and every finding must be of that one commit: a row another table's leaf
/// covers (a transaction carries its trigger's agent) may be named beside it, a row of another commit never.
async fn named_changed(lane: &Lane, writer: &Writer, table: SealTable, what: &str) -> Result<(), String> {
    let report = lane.walls.verify(writer, &Publication::Nothing).await.map_err(shown)?;
    let named = report.findings().iter().find(|finding| matches!(finding, Finding::RowChanged { table: found, .. } if *found == table));
    let Some(commit) = named.map(Finding::at) else {
        return Err(format!("{what}: want a RowChanged of {table:?}, got {:?}", report.findings()));
    };
    let elsewhere = report.findings().iter().any(|finding| !matches!(finding, Finding::RowChanged { .. }) || finding.at() != commit);
    if elsewhere { Err(format!("{what}: a finding outside the changed commit: {:?}", report.findings())) } else { Ok(()) }
}

#[test]
fn immutable_a_trigger_row_changed_outside_the_engine_is_named_by_the_seal() -> Result<(), String> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let done = applied(writer.apply(world.start()?.0).await, "a start")?;
        let trigger = acts(&lane.walls, &writer).await?.headers.iter().find(|header| header.id() == done.transaction()).map(|header| header.trigger());
        let trigger = trigger.ok_or_else(|| String::from("the start's transaction is not held"))?;
        Tamper::on(&lane)
            .await?
            .update(Query::update().table(TriggerColumn::Table).value(TriggerColumn::Agent, id_is(id::issue())).and_where(Expr::col(TriggerColumn::Id).eq(id_is(trigger))))
            .await?;
        named_changed(&lane, &writer, SealTable::Triggers, "a trigger's agent changed").await
    })
}

#[test]
fn immutable_an_action_row_changed_outside_the_engine_is_named_by_the_seal() -> Result<(), String> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let first = world.start()?.0;
        ok(writer.apply(first.clone()).await, "a start")?;
        ok(writer.apply(world.start()?.0).await, "a second start")?;
        let held = acts(&lane.walls, &writer).await?;
        let trigger = held.headers.iter().find(|header| header.id() == first.transaction()).map(transaction::Header::<engine::cause::Cause, _>::trigger);
        let trigger = trigger.ok_or_else(|| String::from("the first start's transaction is not held"))?;
        let action = held.actions.iter().find(|row| row.trigger() == trigger).map(action::Row::id);
        let action = action.ok_or_else(|| String::from("the first start has no action"))?;
        let elsewhere = held.actions.iter().find(|row| row.id() != action).map(action::Row::trigger).ok_or_else(|| String::from("no second action"))?;
        // Another trigger that exists, so the action's own reference still holds and only its leaf can tell.
        Tamper::on(&lane)
            .await?
            .update(Query::update().table(ActionColumn::Table).value(ActionColumn::Trigger, id_is(elsewhere)).and_where(Expr::col(ActionColumn::Id).eq(id_is(action))))
            .await?;
        named_changed(&lane, &writer, SealTable::Actions, "an action's trigger changed").await
    })
}

#[test]
fn immutable_a_node_row_changed_outside_the_engine_is_named_by_the_seal() -> Result<(), String> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        ok(writer.apply(world.start()?.0).await, "a start")?;
        let node = acts(&lane.walls, &writer).await?.nodes.last().map(node::Header::id).ok_or_else(|| String::from("no node"))?;
        Tamper::on(&lane)
            .await?
            .update(
                Query::update()
                    .table(NodeVersionColumn::Table)
                    .value(NodeVersionColumn::Time, Expr::val(Cell::Time(time::parse(2).map_err(shown)?).value()))
                    .and_where(Expr::col(NodeVersionColumn::Node).eq(id_is(node))),
            )
            .await?;
        named_changed(&lane, &writer, SealTable::Nodes, "a node's time changed").await
    })
}

#[test]
fn immutable_a_node_fact_changed_outside_the_engine_is_named_by_the_seal() -> Result<(), String> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let attribute = id::issue();
        ok(writer.apply(world.declares_flag(attribute)?).await, "the wall declares a yes or no")?;
        let approving = world.starts_as(World::approval(attribute, Decision::Approved)?, "an approval")?;
        ok(writer.apply(approving).await, "an act whose node states an approval")?;
        let node = acts(&lane.walls, &writer).await?.node_facts.first().map(node::FactRow::node).ok_or_else(|| String::from("no node fact"))?;
        Tamper::on(&lane)
            .await?
            .update(
                Query::update()
                    .table(NodeFactColumn::Table)
                    .value(NodeFactColumn::Value, Expr::val(Cell::Bytes(vec![0]).value()))
                    .and_where(Expr::col(NodeFactColumn::Node).eq(id_is(node))),
            )
            .await?;
        named_changed(&lane, &writer, SealTable::Nodes, "an approval turned to a rejection").await
    })
}
