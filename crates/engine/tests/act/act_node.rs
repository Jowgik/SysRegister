//! The act node (docs/design.md, section 3): written once, holding the operation and level it entered by and the grant used; its
//! members derived from the act and written as no membership row.

use crate::common::{ActWorld, World, act_node, applied, found, lane, ok, denied, rows, run};
use node::change::Change;
use store::node::change::Column as MembershipColumn;
use node::member::Member;
use node::refusal::Refusal as NodeRefusal;
use action::operation::{Called, Operation};
use std::collections::BTreeSet;
use engine::cause::Cause;
use support::failure::Failure;

const ALL: [Operation; 4] = [Operation::Declare, Operation::Start, Operation::Join, Operation::Leave];

#[test]
fn connected_the_members_of_an_act_node_are_derived_and_written_as_no_row() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &ALL).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let unit = wall.world.starting()?;
        let done = applied(wall.writer.apply(wall.world.starts(&unit)?).await, "start a unit")?;
        let node = act_node(&lane.walls, &wall.writer, done.transaction()).await?;
        let members = lane.walls.act_members(&wall.writer, node.node()).await?;
        let has = |want: fn(&Member) -> bool| members.iter().filter(|member| want(member)).count();
        let started = members.contains(&Member::Record(unit.unit()));
        if members.len() != 4
            || !started
            || has(|member| matches!(member, Member::Trigger(_))) != 1
            || has(|member| matches!(member, Member::Action(_))) != 1
            || !members.contains(&Member::Transaction(done.transaction()))
        {
            return Err(Failure::unequal("the act node's derived members", &("its trigger", "its action", done.transaction(), unit.unit()), &members));
        }
        let held: Vec<Change<base::mark::Read>> = rows(&lane.walls, &wall.writer, MembershipColumn::Table).await?;
        if held.iter().any(|row| row.node() == node.node()) {
            return Err(Failure::unequal("the membership rows that name the act node", &"none", &node.node()));
        }
        Ok(())
    })
}

#[test]
fn correct_an_act_records_one_operation_or_a_mixed_set_of_them() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &ALL).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let one = wall.world.starting()?;
        let single = applied(wall.writer.apply(wall.world.starts(&one)?).await, "one operation: start")?;
        let called = act_node(&lane.walls, &wall.writer, single.transaction()).await?.called();
        if called != Called::One(Operation::Start) {
            return Err(Failure::unequal("the operation the act node records", &Operation::Start, &called));
        }
        // Start and join in one act carry a mixed set of two operations across units.
        let two = wall.world.starting()?;
        let join_node = crate::common::grant_node(&lane.walls, &wall.writer, Operation::Start).await?;
        let command = wall.world.delivered(wall.world.starts(&two)?.joining(&one, &join_node))?;
        let mixed = applied(wall.writer.apply(command).await, "two operations in one act")?;
        let wanted = Called::Many(BTreeSet::from([Operation::Start, Operation::Join]));
        let called = act_node(&lane.walls, &wall.writer, mixed.transaction()).await?.called();
        if called != wanted {
            return Err(Failure::unequal("the mixed operations the act node records", &wanted, &called));
        }
        Ok(())
    })
}

#[test]
fn enforced_a_request_cannot_join_a_member_to_an_act_node() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &ALL).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let unit = wall.world.starting()?;
        let done = applied(wall.writer.apply(wall.world.starts(&unit)?).await, "start")?;
        let node = act_node(&lane.walls, &wall.writer, done.transaction()).await?;
        let nodes: Vec<node::Header<base::mark::Read>> = rows(&lane.walls, &wall.writer, store::node::Column::Table).await?;
        let header = nodes.into_iter().find(|header| header.id() == node.node()).ok_or_else(|| Failure::missing("row of the act node", &node.node()))?;
        let cause = Cause::of_node(NodeRefusal::ActNodeTakesNoRequest);
        denied(wall.writer.apply(wall.world.command("join an act node", Vec::new())?.joining(&unit, &header)).await, &cause, "a join at an act node")?;
        Ok(())
    })
}

#[test]
fn correct_a_start_stating_an_attribute_its_kind_does_not_describe_is_refused_and_writes_no_unit() -> Result<(), Failure> {
    // The strict side of the fixtures' kind: the agent kind describes its state and the world's attribute, and an attribute the
    // wall declares but the kind does not is denied (JG1205), beside the good start of a described one.
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &ALL).await?;
        let stranger = base::id::issue();
        let declared = engine::declaration::fact::FactDeclaration::parse(&stranger.to_string(), &World::any_text())?;
        ok(wall.writer.apply(wall.world.bootstrap()?.declaring(engine::command::Declare::Fact(declared))).await, "declare")?;
        let before = crate::common::count(&lane.walls, &wall.writer, store::record::start::StartColumn::Table).await?;
        let facts_before = crate::common::count(&lane.walls, &wall.writer, store::record::fact::FactColumn::Table).await?;
        let kept = wall.world.starting()?;
        ok(wall.writer.apply(wall.world.starts(&kept)?).await, "a start stating only what the kind describes")?;
        let value = base::fact::FactValue::text(base::text::parse("a stranger")?)?;
        let other = wall.world.starting()?.stating(engine::command::FactAsk::new(stranger, value, record::fact::Stance::Assert));
        let cause = Cause::Kind(engine::kind_rules::refusal::Rule::Unit(unit::refusal::Refusal::AttributeNotInKind));
        denied(wall.writer.apply(wall.world.starts(&other)?).await, &cause, "a start stating an attribute the kind does not describe")?;
        let starts: Vec<record::start::Start<base::mark::Read>> = rows(&lane.walls, &wall.writer, store::record::start::StartColumn::Table).await?;
        if starts.iter().any(|row| row.unit() == other.unit()) {
            return Err(Failure::unequal("the unit rows of the refused start", &"none", &other.unit()));
        }
        let held = crate::common::count(&lane.walls, &wall.writer, store::record::start::StartColumn::Table).await?;
        let want = before.checked_add(1).ok_or_else(|| Failure::overflow("a count of rows"))?;
        if held != want {
            return Err(Failure::unequal("the start rows after one applied and one refused start", &want, &held));
        }
        let facts = crate::common::count(&lane.walls, &wall.writer, store::record::fact::FactColumn::Table).await?;
        let want_facts = facts_before.checked_add(2).ok_or_else(|| Failure::overflow("a count of rows"))?;
        if facts != want_facts {
            return Err(Failure::unequal("the fact rows, the applied start's state and name and none of the refused one", &want_facts, &facts));
        }
        Ok(())
    })
}
