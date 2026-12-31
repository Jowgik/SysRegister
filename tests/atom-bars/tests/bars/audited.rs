//! Audited (bar 10) for the action and node atoms: every action and every node, of an applied act and of a refused one,
//! shows who acted (the agent), under which action, and why (the transaction's reason): the action names its trigger, the
//! trigger its agent and action, and the membership that places the action at its node names the transaction whose reason
//! is the one stated. A node and each of its facts show the same through the transaction of the act that began it. The
//! engine's own check (crates/engine/tests/bars/audited.rs) reads transactions and triggers only.

use crate::common::{Acts, Failure, World, acts, founded, run};
use node::fact::Decision;
use engine::command::Command;
use engine::outcome::Outcome;
use std::collections::BTreeMap;
use base::id::{self, Uuid};
use transaction::Header;

/// A wall with applied and refused acts, two of them stating an approval, and the reason each transaction was asked with.
async fn acted() -> Result<(World, Acts, BTreeMap<Uuid, String>), Failure> {
    let mut world = World::new();
    let (lane, writer) = founded(&mut world, engine::writer::Clock::System).await?;
    let attribute = id::issue();
    let commands: Vec<Command> = vec![
        world.bootstrap()?.into(),
        world.declares_flag(attribute)?.into(),
        world.moves_to(&world.holder()?, "moves to the holder kind")?,
        world.opens_treasury()?,
        world.start()?.0,
        world.change(id::issue(), &world.holder()?, 1)?,
        world.starts_as(World::approval(attribute, Decision::Approved)?, "an approval")?,
        world.change(id::issue(), &world.holder()?, 1)?.stating(World::approval(attribute, Decision::Rejected)?),
    ];
    let mut reasons = BTreeMap::new();
    // The founding act was applied with the wall's founding: its reason is read back like the others'.
    let founding = world.founding()?.transaction();
    let founded = acts(&lane.walls, &writer).await?.headers.iter().find(|header| header.id() == founding).map(|header| header.reason().to_owned());
    let _first = reasons.insert(founding, founded.ok_or_else(|| Failure::missing("header of the founding act", &founding))?);
    let mut refusals = 0_usize;
    for command in commands {
        let tx = command.transaction();
        match writer.apply(command).await? {
            Outcome::Applied(_) => {}
            Outcome::Refused(_) | Outcome::Repeated(_) => refusals = refusals.checked_add(1).ok_or_else(|| Failure::overflow("the count of refusals"))?,
            Outcome::Unproven(refusal) => return Err(Failure::from(refusal).within("the proof of a trigger")),
        }
        let held = acts(&lane.walls, &writer).await?;
        let reason = held.headers.iter().find(|header| header.id() == tx).map(|header| header.reason().to_owned());
        let _first = reasons.insert(tx, reason.ok_or_else(|| Failure::missing("header of this transaction", &tx))?);
    }
    if refusals != 2 {
        return Err(Failure::unequal("the count of refusals", &2, &refusals));
    }
    Ok((world, acts(&lane.walls, &writer).await?, reasons))
}

/// The transaction of the act whose node is `node`, with its agent, action and reason checked against its trigger and what
/// was asked.
fn shown_by<'held>(world: &World, held: &'held Acts, reasons: &BTreeMap<Uuid, String>, node: Uuid) -> Result<&'held Header<engine::cause::Cause, base::mark::Read>, Failure> {
    // The members of an act node are derived from its transaction's rows, and its own row names that transaction.
    let tx = held.act_nodes.iter().find(|row| row.node() == node).map(action::node::Row::transaction).ok_or_else(|| Failure::missing("act whose node is this one", &node))?;
    let header = held.headers.iter().find(|header| header.id() == tx).ok_or_else(|| Failure::missing("header of the member transaction", &tx))?;
    let trigger = held.triggers.iter().find(|trigger| trigger.id() == header.trigger()).ok_or_else(|| Failure::missing("trigger of the transaction", &header.trigger()))?;
    // The claim names the action of the operation or mixed set the act called (design.md E1); an act that called no operation is
    // the signer's own action.
    let expected = match held.act_nodes.iter().find(|row| row.node() == node).map(action::node::Row::called) {
        Some(action::operation::Called::One(operation)) => operation.action()?,
        Some(action::operation::Called::Many(operations)) => action::operation::Called::<engine::cause::Cause>::Many(operations).claimed_action()?,
        Some(action::operation::Called::NoSingleOne | action::operation::Called::Unheld(_)) | None => world.action,
    };
    if trigger.agent() != world.agent || trigger.action() != expected {
        return Err(Failure::unequal("the agent and the action an act's trigger shows", &(world.agent, expected), &(trigger.agent(), trigger.action())));
    }
    match reasons.get(&tx) {
        Some(reason) if reason == header.reason() && !reason.is_empty() => Ok(header),
        other => Err(Failure::unequal("the reason of the transaction, the one asked", &other, header.reason())),
    }
}

#[test]
fn audited_every_action_applied_or_refused_shows_its_agent_its_action_and_its_reason() -> Result<(), Failure> {
    run(async {
        let (world, held, reasons) = acted().await?;
        for action in &held.actions {
            let header = shown_by(&world, &held, &reasons, action.node())?;
            if header.trigger() != action.trigger() {
                return Err(Failure::unequal("the trigger of an action, its transaction's", &header.trigger(), &action.trigger()));
            }
            let placed = held.act_nodes.iter().any(|row| row.node() == action.node() && row.transaction() == header.id());
            if !placed {
                return Err(Failure::missing("act node that places the action at its node by its transaction", &(action.node(), header.id())));
            }
        }
        if held.actions.len() == reasons.len() { Ok(()) } else { Err(Failure::unequal("the count of actions, one an act", &reasons.len(), &held.actions.len())) }
    })
}

#[test]
fn audited_every_node_and_node_fact_shows_its_agent_its_action_and_its_reason() -> Result<(), Failure> {
    run(async {
        let (world, held, reasons) = acted().await?;
        // The nodes of the wall are the acts' nodes and the grant nodes the founding act began; an act's node shows its act.
        for node in held.nodes.iter().filter(|node| held.act_nodes.iter().any(|act| act.node() == node.id())) {
            let _header = shown_by(&world, &held, &reasons, node.id())?;
        }
        for fact in &held.node_facts {
            let _header = shown_by(&world, &held, &reasons, fact.node())?;
        }
        if held.node_facts.len() == 1 { Ok(()) } else { Err(Failure::unequal("the count of node facts, the approval of the applied act", &1_usize, &held.node_facts.len())) }
    })
}
