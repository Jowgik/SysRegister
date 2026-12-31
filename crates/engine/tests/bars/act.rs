//! The act (founder-rulings.md#trigger-and-action, founder-rulings.md#transaction, the four answers of 2026-11-11): every
//! write begins its own node, which holds its trigger, its action and its transaction; the memberships are rows of the
//! transaction that made them; an approval is a fact of the node; one operation is one act (design.md 4.2), and the action
//! records the operation it called and the level it entered by; a refusal is recorded with its node, action and memberships;
//! and the whole is one database transaction, sealed like the other tables. Each rule has its good case beside its refusal case.

use base::id as attribute;
use crate::common::{Failure, Mounting as _, Lane, World, applied, count, ok, one, rows, run, triggers};
use action::node::Row as ActNodeRow;
use store::action::node::Column as ActNodeColumn;
use action::Row as ActionRow;
use store::action::Column as ActionColumn;
use action::operation::{Called, Level, Operation};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use base::fact::FactValue;
use engine::command::{Command, Declare, Starting};
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::writer::{Clock, Writer};
use store::node::change::Column as MembershipColumn;
use node::fact::{Ask, Decision};
use node::member::Member;
use node::{FactRow, Header as NodeHeader};
use store::node::{Column as NodeColumn, FactColumn as NodeFactColumn};
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query};
use seal::publish::Publication;
use seal::table::Table as SealTable;
use engine::cause::Cause;
use store::trigger::Column as TriggerColumn;
use base::id;
use store::stored::Cell;
use seal::verify::Finding;

/// How many rows each table of the act holds.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Held {
    triggers: i64,
    nodes: i64,
    actions: i64,
    memberships: i64,
    transactions: i64,
    node_facts: i64,
}

async fn held(lane: &Lane, writer: &Writer) -> Result<Held, Failure> {
    Ok(Held {
        triggers: count(&lane.walls, writer, TriggerColumn::Table).await?,
        nodes: count(&lane.walls, writer, NodeColumn::Table).await?,
        actions: count(&lane.walls, writer, ActionColumn::Table).await?,
        memberships: count(&lane.walls, writer, MembershipColumn::Table).await?,
        transactions: count(&lane.walls, writer, store::transaction::Column::Table).await?,
        node_facts: count(&lane.walls, writer, NodeFactColumn::Table).await?,
    })
}

/// `held` with these many more rows in each table: triggers, nodes, actions, memberships, transactions, node facts.
fn plus(held: &Held, more: [i64; 6]) -> Result<Held, Failure> {
    let add = |now: i64, extra: i64| now.checked_add(extra).ok_or(Failure::overflow("a count of rows"));
    let [triggers, nodes, actions, memberships, transactions, node_facts] = more;
    Ok(Held {
        triggers: add(held.triggers, triggers)?,
        nodes: add(held.nodes, nodes)?,
        actions: add(held.actions, actions)?,
        memberships: add(held.memberships, memberships)?,
        transactions: add(held.transactions, transactions)?,
        node_facts: add(held.node_facts, node_facts)?,
    })
}

fn same(what: &str, got: &Held, want: &Held) -> Result<(), Failure> {
    if got == want { Ok(()) } else { Err(Failure::unequal("the rows of each table", want, got).within(what)) }
}

fn open_start(world: &World) -> Result<Starting, Failure> {
    world.valued_starting(World::sides(true, true))
}

async fn verified(lane: &Lane, writer: &Writer, what: &str) -> Result<(), Failure> {
    let report = lane.walls.verify(writer, &Publication::Nothing).await?;
    if report.findings().is_empty() { Ok(()) } else { Err(Failure::unequal("the findings of the wall", "none", report.findings()).within(what)) }
}

#[test]
fn correct_every_write_begins_its_node_holding_its_trigger_action_and_transaction() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let before = held(&lane, &writer).await?;
        let done = applied(writer.apply(world.start(World::sides(true, true))?.0).await, "a start")?;
        // The act node's members are derived and written as no membership row (design.md section 3): the node, its action, its
        // trigger and its transaction are written, and no membership.
        same("a start begins one node", &held(&lane, &writer).await?, &plus(&before, [1, 1, 1, 0, 1, 0])?)?;
        let nodes: Vec<NodeHeader<base::mark::Read>> = rows(&lane.walls, &writer, NodeColumn::Table).await?;
        let actions: Vec<ActionRow<base::mark::Read>> = rows(&lane.walls, &writer, ActionColumn::Table).await?;
        let acts: Vec<ActNodeRow<Cause, base::mark::Read>> = rows(&lane.walls, &writer, ActNodeColumn::Table).await?;
        let triggers = triggers(&lane.walls, &writer).await?;
        let tx = done.transaction();
        let act = acts.iter().find(|act| act.transaction() == tx).ok_or_else(|| Failure::missing("act node of the transaction", &tx))?;
        let node = act.node();
        if !nodes.iter().any(|header| header.id() == node) {
            return Err(Failure::missing("node the act node row names", &node));
        }
        let action = actions.iter().find(|action| action.node() == node).ok_or_else(|| Failure::missing("action of the node", &node))?;
        if act.called() != Called::One(Operation::Start) || act.level() != Level::Unit {
            return Err(Failure::unequal("the operation and the level the act node of a start records (design.md 4.2)", &(Operation::Start, Level::Unit), &act));
        }
        let trigger = triggers.iter().find(|trigger| trigger.transaction() == tx).ok_or_else(|| Failure::missing("trigger of the transaction", &tx))?;
        let members = lane.walls.act_members(&writer, node).await?;
        let want = [Member::Trigger(trigger.id()), Member::Action(action.id()), Member::Transaction(tx)];
        for member in want {
            if !members.contains(&member) {
                return Err(Failure::unequal("a member of the act's node", &member, &members));
            }
        }
        let record = members.iter().filter(|member| matches!(member, Member::Record(_))).count();
        if members.len() == 4 && record == 1 {
            Ok(())
        } else {
            Err(Failure::unequal("the members and those of a record unit, for the act's three units and the unit it started", &(4_i32, 1_i32), &(members.len(), record)))
        }
    })
}

#[test]
fn correct_a_refused_write_still_begins_its_node_and_records_its_action_and_memberships() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let before = held(&lane, &writer).await?;
        let paths = count(&lane.walls, &writer, store::transaction::path::Column::Table).await?;
        match writer.apply(world.change(id::issue(), 1)?).await {
            Ok(Outcome::Refused(done)) if done.cause() == Cause::Transaction(transaction::refusal::Refusal::PathUnitUnknown) => {}
            other => return Err(Failure::unrefused(&transaction::refusal::Refusal::PathUnitUnknown, &other).within("a change of a unit with no start")),
        }
        same("a refusal writes its node, action, memberships and refused transaction", &held(&lane, &writer).await?, &plus(&before, [1, 1, 1, 0, 1, 0])?)?;
        let left = count(&lane.walls, &writer, store::transaction::path::Column::Table).await?;
        if left != paths {
            return Err(Failure::unequal("the paths after a refusal, which moves no value", &paths, &left));
        }
        verified(&lane, &writer, "a wall with a refusal").await
    })
}

#[test]
fn correct_an_approval_is_a_fact_of_the_act_node_and_a_rejection_is_the_other_value() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let attribute = attribute::issue();
        // The wall declares the attribute as a yes or no, the type and limits the approval is checked against.
        let name = attribute.to_string();
        let limits = StatedLimits::yes_no(0, 1);
        let declaration = FactDeclaration::parse(&name, &limits)?;
        ok(writer.apply(world.declaring("declares")?.declaring(Declare::Fact(declaration.clone()))).await, "the wall declares a yes or no")?;
        for decision in [Decision::Approved, Decision::Rejected] {
            let approval = declaration.approve(decision)?;
            let command = world.starts(&open_start(&world)?)?.stating(Ask::from(approval));
            ok(writer.apply(command).await, "an act that states an approval")?;
        }
        let facts: Vec<FactRow<base::mark::Read>> = rows(&lane.walls, &writer, NodeFactColumn::Table).await?;
        let mut values: Vec<bool> = Vec::new();
        for row in &facts {
            if row.fact().attribute() != attribute {
                return Err(Failure::unequal("the attribute of a node fact", &attribute, &row.fact().attribute()));
            }
            match row.fact().value() {
                FactValue::YesNo { 0: flag, .. } => values.push(*flag),
                other @ (FactValue::Time { .. } | FactValue::Amount { .. } | FactValue::Text { .. } | FactValue::Bytes { .. } | FactValue::Number { .. } | FactValue::Decimal { .. }) => {
                    return Err(Failure::unequal("the value of an approval", "a yes or no", other));
                }
            }
        }
        values.sort_unstable();
        if values == [false, true] { Ok(()) } else { Err(Failure::unequal("the approvals stated, one rejected and one approved", &[false, true], &values)) }
    })
}

#[test]
fn atomic_a_transaction_id_of_an_earlier_act_is_refused_and_leaves_no_row() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let old = world.start(World::sides(true, true))?.0;
        ok(writer.apply(old.clone()).await, "a start that takes its transaction id")?;
        let again = Command::beside(&old, world.received()?, String::from("a transaction id of an earlier act"), Vec::new())?.starting(open_start(&world)?);
        let before = held(&lane, &writer).await?;
        let units = count(&lane.walls, &writer, store::record::start::StartColumn::Table).await?;
        match writer.apply(again).await {
            Err(Refusal::UniqueViolation(_)) => {}
            other => return Err(Failure::unequal("a transaction id of an earlier act", "UniqueViolation (JG601)", &other)),
        }
        same("a failed act leaves no row", &held(&lane, &writer).await?, &before)?;
        let left = count(&lane.walls, &writer, store::record::start::StartColumn::Table).await?;
        if left != units {
            return Err(Failure::unequal("the units after a failed act, none of its own", &units, &left));
        }
        // The writer goes on: an act with a transaction id of its own is applied whole.
        ok(writer.apply(world.starts(&open_start(&world)?)?).await, "the writer after a failed act")
    })
}

#[test]
fn audited_the_rows_of_the_act_are_sealed_and_a_removed_act_node_row_is_named() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let lane = crate::common::lane_of(4).await?;
        let url = lane.url.clone();
        let writer = lane.found(&mut world, Clock::System).await?;
        world.wall = writer.wall();
        world.boot(&writer).await?;
        let done = applied(writer.apply(world.start(World::sides(true, true))?.0).await, "a start")?;
        verified(&lane, &writer, "a clean wall of acts").await?;
        // A superuser outside the engine removes the act node's own row (its members are derived and written as no row, design.md
        // section 3), with a statement sea-query builds: the engine's own store offers no delete.
        let (sql, values) = Query::delete()
            .from_table(store::action::node::Column::Table)
            .and_where(Expr::col(store::action::node::Column::Transaction).eq(Expr::val(Cell::Id(done.transaction()).value())))
            .build(PostgresQueryBuilder);
        let pool = sqlx::postgres::PgPoolOptions::new().max_connections(1).connect(&url).await?;
        let mut query = sqlx::query(engine::store::Prepared::checked(sql));
        for value in values.0 {
            query = engine::bind::Param::of(value)?.bind(query);
        }
        let removed = query.execute(&pool).await?;
        if removed.rows_affected() == 0 {
            return Err(Failure::unequal("the rows the removal touched", "at least one", &removed.rows_affected()));
        }
        let report = lane.walls.verify(&writer, &Publication::Nothing).await?;
        if report.findings().iter().any(|finding| matches!(finding, Finding::<Refusal>::RowRemoved { table: SealTable::ActNodes, .. })) {
            Ok(())
        } else {
            Err(Failure::missing("finding that names the removed act node row", report.findings()))
        }
    })
}
