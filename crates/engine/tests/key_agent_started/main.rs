//! A key names an agent the wall started (docs/defects.md row 138; ADR 0009: "Every later agent starts on the same wall by an act that
//! starts an Agent unit under the generic Agent kind with its origin, its public key and its grants"). A key begun for an id the wall
//! never started, or for a unit of another class than Agent, is refused `KeyAgentNotStarted` (JG438), recorded, and no key row is
//! written; a key for an Agent unit the wall started is applied. No assert macro (clippy.toml): each check returns `Result<(), Failure>` (`support::failure`).

use base::id::{self, Uuid};
use engine::cause::Cause;
use fixture::mounted::one;
use fixture::outcome::{denied, ok, run};
use fixture::world::World;
use support::failure::Failure;
use trigger::key::{KeyNamed, OriginKey};
use trigger::refusal::Refusal as TriggerRefusal;

/// A fresh key of `world`'s origin naming `agent`.
fn key_for(world: &World, agent: Uuid) -> Result<OriginKey, Failure> {
    let (key, secret): (Uuid, Vec<u8>) = (id::issue(), id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect());
    Ok(OriginKey::new(|named| match named { KeyNamed::Origin => world.origin, KeyNamed::Id => key, KeyNamed::Agent => agent }, &secret)?)
}

#[test]
fn connected_a_key_for_an_agent_never_started_or_of_another_class_is_refused_and_a_started_agents_key_is_applied() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        let refused = || Cause::Trigger(TriggerRefusal::KeyAgentNotStarted);

        // An id the wall never started.
        let never = world.command("begins a key for an agent never started", Vec::new())?.beginning_key(key_for(&world, id::issue())?.public());
        denied(writer.apply(never).await, &refused(), "a key for an agent never started")?;

        // A unit the wall started under an entity kind: no agent.
        let entity = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&entity)?).await, "an entity unit started")?;
        let of_entity = world.command("begins a key for an entity unit", Vec::new())?.beginning_key(key_for(&world, entity.unit())?.public());
        denied(writer.apply(of_entity).await, &refused(), "a key for a unit of the entity class")?;

        // The good case: an Agent unit the wall started.
        let agent = world.starting()?;
        ok(writer.apply(world.starts(&agent)?).await, "an agent started under the Agent kind")?;
        let of_agent = world.command("begins a key for a started agent", Vec::new())?.beginning_key(key_for(&world, agent.unit())?.public());
        ok(writer.apply(of_agent).await, "a key for a started agent")?;
        Ok(())
    })
}
