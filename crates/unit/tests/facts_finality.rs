//! The marks that outlive a declaration: a fact marked fixed (write once) is read back in the kind's sealed body, and a state
//! marked final (settled) has no outgoing step in its version. Tests use no assert macro (clippy.toml).

use base::id::{self, Uuid};
use support::failure::Failure;
use unit::access::Access;
use unit::agent::Agent;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::refusal::Refusal;
use unit::mods::{Change, Mod, Shifts};
use unit::shelf::{Class, Shelf};

mod common;

fn entity(state: Uuid, note: Uuid) -> Result<Entity, Refusal> {
    Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?.with(note, Sensitivity::NotSensitive)
}

/// A fact marked fixed (write once) is read back from the sealed kind body, and another fact stays free; `write_once` is the same
/// mark.
#[test]
fn correct_entity_a_fixed_fact_is_marked_and_reads_back() -> Result<(), Failure> {
    let (state, note, other) = (id::issue(), id::issue(), id::issue());
    let kind = entity(state, note)?
        .with(other, Sensitivity::NotSensitive)?
        .fixed(note)?
        .fixed(other)?;
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("fixed", kind.clone())?;
    let back = common::read::<Entity>(Class::Entity.number(), version.name(), version.version(), &version.encoded())?;
    let fixed: Vec<Uuid> = kind.fixed_attributes().collect();
    let read: Vec<Uuid> = back.body().fixed_attributes().collect();
    let results = (kind.is_fixed(note), kind.is_fixed(other), back.body().is_fixed(note), fixed == read, *back.body() == kind);
    if results == (true, true, true, true, true) {
        Ok(())
    } else {
        Err(Failure::unequal("the fixed marks and their readback", &(true, true, true, true, true), &results))
    }
}

/// A fixed mark on an attribute the kind does not describe is refused.
#[test]
fn correct_entity_a_fixed_fact_not_in_the_kind_is_refused() -> Result<(), Failure> {
    let (state, note, outside) = (id::issue(), id::issue(), id::issue());
    let refused = entity(state, note)?.fixed(outside);
    if refused == Err(Refusal::AttributeNotInKind) {
        Ok(())
    } else {
        Err(Failure::unrefused(&Refusal::AttributeNotInKind, &refused))
    }
}

/// A state marked final (settled) has no outgoing step, refuses a later step out of it, and reads back in the sealed body; a state
/// the kind does not name is refused.
#[test]
fn correct_entity_a_final_state_is_marked_read_back_and_cannot_gain_an_outgoing_step() -> Result<(), Failure> {
    let (state, note) = (id::issue(), id::issue());
    let kind = entity(state, note)?.then("open", "approved")?.settled("approved")?;
    let unknown = entity(state, note)?.settled("missing");
    let outgoing = entity(state, note)?.then("open", "closed")?.settled("open");
    let leaving = kind.clone().then("approved", "denied");
    let moving = kind.moves("approved", "denied");
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("final", kind.clone())?;
    let back = common::read::<Entity>(Class::Entity.number(), version.name(), version.version(), &version.encoded())?;
    let states: Vec<String> = back.body().final_states().map(str::to_owned).collect();
    let results = (kind.is_final("approved"), kind.is_final("open"), unknown, outgoing, leaving, moving, states, *back.body() == kind);
    let want = (
        true,
        false,
        Err(Refusal::StateUnknown),
        Err(Refusal::FinalStateReopened),
        Err(Refusal::FinalStateReopened),
        Err(Refusal::TransitionRefused),
        vec![String::from("approved")],
        true,
    );
    if results == want {
        Ok(())
    } else {
        Err(Failure::unequal("the final state's mark, refusals and readback", &"approved final, no outgoing step", &results))
    }
}

/// The agent kind holds the same fixed and final marks and reads them back through its own body.
#[test]
fn correct_agent_fixed_and_final_marks_read_back() -> Result<(), Failure> {
    let (state, note) = (id::issue(), id::issue());
    let kind = Agent::new(state, "open", Sensitivity::NotSensitive, Access::Open)?
        .with(note, Sensitivity::NotSensitive)?
        .fixed(note)?
        .then("open", "approved")?
        .settled("approved")?;
    let (_shelf, version) = Shelf::<Agent>::of(id::issue()).declared("actor", kind.clone())?;
    let back = common::read::<Agent>(Class::Agent.number(), version.name(), version.version(), &version.encoded())?;
    let results = (back.body().is_fixed(note), back.body().is_final("approved"), *back.body() == kind);
    if results == (true, true, true) {
        Ok(())
    } else {
        Err(Failure::unequal("the agent's fixed and final marks read back", &(true, true, true), &results))
    }
}

/// A mod may mark a fact fixed or a state final (tightening) and dropping either loosens; a mod that adds a step and settles a
/// state that leaves it cannot be built.
#[test]
fn correct_mods_add_and_drop_fixed_and_final_marks_with_their_shift() -> Result<(), Failure> {
    let (state, note) = (id::issue(), id::issue());
    let base = entity(state, note)?.then("open", "approved")?;
    let fixed = base.clone().fixed(note)?;
    let settled = base.clone().settled("approved")?;
    let plain = entity(state, note)?.then("open", "approved")?;
    let marked = fixed.clone();
    let (_shelf, version) = Shelf::<Entity>::of(id::issue()).declared("base", fixed.clone())?;
    let dropped = Mod::of(&version, plain.clone())?.shift(&version)?;
    let added = fixed.clone().shift(&base);
    let final_added = settled.shift(&base);
    let final_dropped = plain.clone().shift(&settled);
    let results = (added.contains(&Change::Tightens), final_added.contains(&Change::Tightens), dropped.contains(&Change::Loosens), final_dropped.contains(&Change::Loosens), marked.is_fixed(note));
    if results == (true, true, true, true, true) {
        Ok(())
    } else {
        Err(Failure::unequal("the mod shifts of fixed and final marks", &(true, true, true, true, true), &results))
    }
}
