//! Enforced (bar 6) for the action and node atoms: an action and a node are made only through the engine's one door, so a
//! trigger its origin did not prove begins no node, no action and no membership; and another company reads and writes none of
//! a wall's actions and nodes (the wall check): every action, node, node fact and membership of a wall names only that wall's
//! triggers, nodes and transactions. The engine's own checks count the record, trigger and transaction tables only
//! (crates/engine/tests/bars/atomic.rs, `atomic_a_trigger_not_proven_writes_nothing`).

use crate::common::{Failure, World, acts, lane, ok, one, rows, run};
use record::start::Start;
use store::record::start::StartColumn;
use engine::command::Command;
use engine::outcome::Outcome;
use engine::writer::Clock;
use node::member::Member;

#[test]
fn enforced_a_trigger_not_proven_begins_no_node_no_action_and_no_membership() -> Result<(), Failure> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let before = acts(&lane.walls, &writer).await?;
        let starting = world.starting(&world.holder()?)?;
        let forged = Command::new(world.received_with(world.forged_key()?)?, String::from("forged"), Vec::new())?.starting(starting);
        match writer.apply(forged).await {
            Ok(Outcome::Unproven(_)) => {}
            other => return Err(Failure::unequal("the outcome of a forged trigger", "Unproven", &other)),
        }
        let after = acts(&lane.walls, &writer).await?;
        let sizes = |held: &crate::common::Acts| [held.actions.len(), held.nodes.len(), held.node_facts.len(), held.memberships.len()];
        if sizes(&after) == sizes(&before) {
            Ok(())
        } else {
            Err(Failure::unequal("the counts of actions, nodes, node facts and memberships after an unproven trigger", &sizes(&before), &sizes(&after)))
        }
    })
}

#[test]
fn enforced_a_walls_actions_nodes_and_memberships_name_only_its_own_units() -> Result<(), Failure> {
    run(async {
        let (mut a, mut b) = (World::new(), World::new());
        let lane = lane().await?;
        let writer_a = lane.found(&mut a, Clock::System).await?;
        let writer_b = lane.found(&mut b, Clock::System).await?;
        (a.wall, b.wall) = (writer_a.wall(), writer_b.wall());
        for (world, writer) in [(&a, &writer_a), (&b, &writer_b)] {
            ok(writer.apply(world.bootstrap()?).await, "the wall's first command")?;
            ok(writer.apply(world.moves_to(&world.holder()?, "moves to the holder kind")?).await, "the wall moves to the kind of its units")?;
            ok(writer.apply(world.start()?.0).await, "a start")?;
        }
        for (world, writer) in [(&a, &writer_a), (&b, &writer_b)] {
            let held = acts(&lane.walls, writer).await?;
            let starts: Vec<Start<base::mark::Read>> = rows(&lane.walls, writer, StartColumn::Table).await?;
            let wall = world.wall;
            let units: Vec<_> = starts.iter().filter(|row| row.wall() == wall).map(Start::unit).collect();
            let triggers: Vec<_> = held.triggers.iter().filter(|row| row.wall() == wall).map(trigger::Trigger::id).collect();
            let nodes: Vec<_> = held.nodes.iter().filter(|row| row.wall() == wall).map(node::Header::id).collect();
            let txs: Vec<_> = held.headers.iter().filter(|row| row.wall() == wall).map(transaction::Header::<engine::cause::Cause, _>::id).collect();
            let actions: Vec<_> = held.actions.iter().filter(|row| row.wall() == wall).collect();
            // Four acts (the founding act, the first command, the wall's move to the kind of its units and a start), each its action and its node, and one grant node for
            // each operation the founding act granted (design.md 4.5).
            let granted = engine::grant::operations().count();
            if actions.len() != 4 || nodes.len() != 4 + granted {
                return Err(Failure::unequal("the counts of the wall's own actions and nodes, 4 act nodes and one grant node for each operation", &(4, 4 + granted), &(actions.len(), nodes.len())));
            }
            if !actions.iter().all(|action| triggers.contains(&action.trigger()) && nodes.contains(&action.node())) {
                return Err(Failure::standing("action of the wall, one of them naming a trigger or a node of another wall", &actions));
            }
            for change in held.memberships.iter().filter(|row| row.wall() == wall) {
                let own_member = match change.member() {
                    Member::Trigger(id) => triggers.contains(&id),
                    Member::Action(id) => actions.iter().any(|action| action.id() == id),
                    Member::Transaction(id) => txs.contains(&id),
                    Member::Node(id) => nodes.contains(&id),
                    Member::Record(id) => units.contains(&id),
                };
                if !own_member || !nodes.contains(&change.node()) || !txs.contains(&change.transaction()) {
                    return Err(Failure::standing("membership of the wall that names a unit of another wall", &[change]));
                }
            }
        }
        Ok(())
    })
}
