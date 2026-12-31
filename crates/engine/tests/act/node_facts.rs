//! A structural node's facts after its start (founder-rulings.md, Decided 2026-11-14b, C; docs/design.md sections 3 and 4.1):
//! stated and taken back by State and Retract, as a unit's are, each change a version of the node's chain with its current
//! row, the node a member of the act's node. Each refusal stands beside its good case.

use crate::common::{ActWorld, World, act_node, applied, found, grant_node, lane, not_granted, ok, denied, rows, run};
use support::failure::Failure;
use action::operation::Operation;
use base::fact::FactValue;
use base::id;
use engine::cause::Cause;
use engine::command::{Changing, Command, FactAsk};
use engine::declaration::refusal::Refusal as DeclarationRefusal;
use node::member::Member;
use node::refusal::Refusal as NodeRefusal;
use node::{Current, FactRow, VersionRow};
use base::id as attribute;
use record::fact::Stance;
use store::node::{CurrentColumn, FactColumn, VersionColumn};
use transaction::refusal::Refusal as TransactionRefusal;
use uuid::Uuid;

const CHANGING: [Operation; 3] = [Operation::Declare, Operation::State, Operation::Retract];

/// A command that changes the facts of the node `node` by `ask`.
fn change(world: &World, node: Uuid, ask: FactAsk) -> Result<Command, Failure> {
    Ok(world.command("changes a node's fact", Vec::new())?.changing(Changing::node(node).stating(ask)))
}

/// The world's attribute taken back with the value `name`.
fn retract(world: &World, name: &str) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(world.attribute, FactValue::text(name)?, Stance::Retract))
}

#[test]
fn correct_a_nodes_fact_is_stated_taken_back_and_stated_again_after_its_start_each_a_version_of_its_chain() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let wall = found(&lane, World::new(), &CHANGING).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let node = grant_node(&lane.walls, &wall.writer, Operation::State).await?;
        let stated = applied(wall.writer.apply(change(&wall.world, node.id(), wall.world.fact("a ward")?)?).await, "state")?;
        let taken = applied(wall.writer.apply(change(&wall.world, node.id(), retract(&wall.world, "a ward")?)?).await, "take back")?;
        let again = applied(wall.writer.apply(change(&wall.world, node.id(), wall.world.fact("another ward")?)?).await, "state again")?;
        let mut versions: Vec<VersionRow<base::mark::Read>> = rows(&lane.walls, &wall.writer, VersionColumn::Table).await?;
        versions.retain(|row| row.node() == node.id());
        versions.sort_by_key(VersionRow::version);
        let numbers: Vec<i64> = versions.iter().map(VersionRow::version).collect();
        if numbers != vec![1, 2, 3, 4] {
            return Err(Failure::unequal("the node's versions", &[1, 2, 3, 4], &numbers));
        }
        let made: Vec<Uuid> = versions.iter().skip(1).map(VersionRow::tx).collect();
        if made != vec![stated.transaction(), taken.transaction(), again.transaction()] {
            return Err(Failure::unequal("the acts that made the later versions", &[stated.transaction(), taken.transaction(), again.transaction()], &made));
        }
        let leaves: std::collections::BTreeSet<[u8; 32]> = versions.iter().map(VersionRow::leaf).collect();
        if leaves.len() != versions.len() {
            return Err(Failure::unequal("the leaves of the node's versions, one each", &versions.len(), &leaves.len()));
        }
        let currents: Vec<Current<base::mark::Read>> = rows(&lane.walls, &wall.writer, CurrentColumn::Table).await?;
        let own: Vec<&Current<base::mark::Read>> = currents.iter().filter(|row| row.node() == node.id()).collect();
        if own.len() != versions.len() || !versions.iter().all(|version| own.iter().any(|row| row.is_of(version))) {
            return Err(Failure::unequal("the node's current rows, one for each of its versions", &versions, &own));
        }
        let mut facts: Vec<FactRow<base::mark::Read>> = rows(&lane.walls, &wall.writer, FactColumn::Table).await?;
        facts.retain(|row| row.node() == node.id() && row.version() > 1);
        facts.sort_by_key(FactRow::version);
        let stances: Vec<Stance> = facts.iter().map(FactRow::stance).collect();
        if stances != vec![Stance::Assert, Stance::Retract, Stance::Assert] {
            return Err(Failure::unequal("the later versions' facts", &[Stance::Assert, Stance::Retract, Stance::Assert], &stances));
        }
        Ok(())
    })
}

#[test]
fn connected_a_node_whose_facts_an_act_changes_is_a_member_of_the_acts_node() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let wall = found(&lane, World::new(), &CHANGING).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let node = grant_node(&lane.walls, &wall.writer, Operation::State).await?;
        let stated = applied(wall.writer.apply(change(&wall.world, node.id(), wall.world.fact("a ward")?)?).await, "state")?;
        let act = act_node(&lane.walls, &wall.writer, stated.transaction()).await?;
        let members = lane.walls.act_members(&wall.writer, act.node()).await?;
        if members.iter().filter(|member| **member == Member::Node(node.id())).count() == 1 { Ok(()) } else {
            Err(Failure::unequal("the members of the act's node, the changed node once among them", &node.id(), &members))
        }
    })
}

#[test]
fn connected_a_change_of_a_node_the_wall_does_not_hold_or_of_an_acts_node_is_refused_beside_a_held_one() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let wall = found(&lane, World::new(), &CHANGING).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let node = grant_node(&lane.walls, &wall.writer, Operation::State).await?;
        let stated = applied(wall.writer.apply(change(&wall.world, node.id(), wall.world.fact("a ward")?)?).await, "a held node")?;
        denied(
            wall.writer.apply(change(&wall.world, id::issue(), wall.world.fact("a ward")?)?).await,
            &Cause::of_node(NodeRefusal::NodeUnknown),
            "a node the wall does not hold",
        )?;
        let act = act_node(&lane.walls, &wall.writer, stated.transaction()).await?;
        denied(
            wall.writer.apply(change(&wall.world, act.node(), wall.world.fact("a ward")?)?).await,
            &Cause::of_node(NodeRefusal::ActNodeTakesNoRequest),
            "an act's node",
        )
    })
}

#[test]
fn enforced_a_change_of_a_nodes_fact_needs_the_grant_for_state() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let wall = found(&lane, World::new(), &[Operation::Declare]).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let node = grant_node(&lane.walls, &wall.writer, Operation::Declare).await?;
        denied(wall.writer.apply(change(&wall.world, node.id(), wall.world.fact("a ward")?)?).await, &not_granted(), "no grant for State")
    })
}

#[test]
fn correct_a_node_fact_of_an_attribute_no_declaration_stands_for_is_refused_with_jg056_beside_a_declared_one() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let wall = found(&lane, World::new(), &CHANGING).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let node = grant_node(&lane.walls, &wall.writer, Operation::State).await?;
        let undeclared = FactAsk::new(attribute::issue(), FactValue::text("a ward")?, Stance::Assert);
        denied(
            wall.writer.apply(change(&wall.world, node.id(), undeclared)?).await,
            &Cause::Declaration(DeclarationRefusal::AttributeNotDeclared),
            "an undeclared attribute",
        )?;
        ok(wall.writer.apply(change(&wall.world, node.id(), wall.world.fact("a ward")?)?).await, "a declared attribute")
    })
}

#[test]
fn correct_a_node_fact_restated_with_the_value_it_holds_changes_nothing_jg512_and_another_value_is_applied() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let wall = found(&lane, World::new(), &CHANGING).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let node = grant_node(&lane.walls, &wall.writer, Operation::State).await?;
        ok(wall.writer.apply(change(&wall.world, node.id(), wall.world.fact("a ward")?)?).await, "state")?;
        denied(
            wall.writer.apply(change(&wall.world, node.id(), wall.world.fact("a ward")?)?).await,
            &Cause::Transaction(TransactionRefusal::ChangesNothing),
            "the value the node holds, again",
        )?;
        ok(wall.writer.apply(change(&wall.world, node.id(), wall.world.fact("another ward")?)?).await, "another value")
    })
}
