//! A read grant given after founding (docs/defects.md row 137; ADR 0009: "Read rights are grants of the same shape naming a read",
//! "An agent may grant only what it holds"; design.md 4.5). The wall's first agent, holding every grant within no clause, gives Alice
//! a read grant within a `Fields` clause by the numbered Grant operation: applied, and her read opens that attribute over the units
//! she owns or holds authority over, never the whole wall. Bob is given Grant and a read of one attribute: a read grant within no
//! clause, or of another attribute, is wider than he holds and refused `GrantCreatedNotHeld` (JG1046); the read of his own attribute
//! is applied. No assert macro (clippy.toml): each check returns `Result<(), String>`.

use action::operation::Operation;
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::command::NewGrant;
use engine::grant::{Clause, ReadBy};
use fixture::mounted::one;
use fixture::outcome::{denied, ok, run, shown};
use fixture::world::World;
use node::refusal::Refusal as NodeRefusal;
use std::collections::BTreeSet;

/// The grant of `operation` held by `holder`, within a `Fields` clause naming `attribute`.
fn reading(holder: &engine::command::Starting, attribute: Uuid) -> NewGrant {
    NewGrant::new(Operation::Read, holder).within(Clause::Fields(BTreeSet::from([attribute])))
}

#[test]
fn correct_a_read_grant_is_given_after_founding_within_its_fields_and_never_wider_than_its_giver_holds() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        let alice = world.starting()?;
        let bob = world.starting()?;
        for agent in [&alice, &bob] {
            ok(writer.apply(world.starts(agent)?).await, "an agent started")?;
        }
        let as_bob = world.as_agent(&writer, bob.unit()).await?;
        let first_unit = world.treasury()?;

        // Before any grant Alice reads nothing.
        match writer.read_scope(ReadBy::Agent(alice.unit()), vec![first_unit]).await {
            Err(engine::refusal::Refusal::Node(NodeRefusal::NotGranted)) => {}
            other => return Err(format!("Alice's read before any grant: want NotGranted, got {other:?}")),
        }

        // The good case: the first agent gives Alice a read of the world's attribute, after founding, by the Grant operation.
        let given = world.command("gives Alice a read of one attribute", Vec::new())?.creating_grant(&reading(&alice, world.attribute)).map_err(shown)?;
        ok(writer.apply(given).await, "the first agent gives Alice a read grant after founding")?;
        let scope = writer.read_scope(ReadBy::Agent(alice.unit()), vec![first_unit]).await.map_err(shown)?;
        if !scope.holds() || scope.reaches_wall() || scope.reads(world.attribute, first_unit) {
            return Err(format!("Alice's granted read: want her attribute over her own units only, got {scope:?}"));
        }

        // Bob holds Grant and a read of the world's attribute alone.
        ok(writer.apply(world.command("gives Bob Grant", Vec::new())?.creating_grant(&NewGrant::new(Operation::Grant, &bob)).map_err(shown)?).await, "the first agent gives Bob Grant")?;
        ok(writer.apply(world.command("gives Bob a read of one attribute", Vec::new())?.creating_grant(&reading(&bob, world.attribute)).map_err(shown)?).await, "the first agent gives Bob a read grant")?;

        // A read within no clause opens every attribute over the whole wall: wider than Bob holds.
        let open = as_bob.command("gives Alice a read of the whole wall", Vec::new())?.creating_grant(&NewGrant::new(Operation::Read, &alice)).map_err(shown)?;
        denied(writer.apply(open).await, Cause::of_node(NodeRefusal::GrantCreatedNotHeld), "a read of the whole wall from a giver holding one attribute")?;

        // A read of an attribute Bob's own read does not open: wider than he holds.
        let other = as_bob.command("gives Alice a read of an attribute he cannot read", Vec::new())?.creating_grant(&reading(&alice, id::issue())).map_err(shown)?;
        denied(writer.apply(other).await, Cause::of_node(NodeRefusal::GrantCreatedNotHeld), "a read of an attribute the giver cannot read")?;

        // The good case beside them: the read Bob holds, given on.
        let within = as_bob.command("gives Alice the read he holds", Vec::new())?.creating_grant(&reading(&alice, world.attribute)).map_err(shown)?;
        ok(writer.apply(within).await, "Bob gives Alice the read he holds")?;
        Ok(())
    })
}
