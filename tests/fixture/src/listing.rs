//! The kind "listing" the tests of moves, mods and refused moves share, its one home (founder, 2026-12-28: "ok"): its first state
//! open, the steps each test names, the fact of its state and the command that steps a listing.

use base::fact::FactValue;
use base::id::Uuid;
use engine::command::{Changing, Command, FactAsk};
use record::fact::Stance;
use support::failure::Failure;
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful as _};

use crate::world::World;

/// "listing" with the steps `steps`, in the order named, its first state open, its state stated under `state`.
///
/// # Errors
/// The kind's refusal of a step.
pub fn listing(state: Uuid, steps: &[(&str, &str)]) -> Result<Entity, Failure> {
    let mut kind = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)?;
    for (from, to) in steps {
        kind = kind.then(from, to)?;
    }
    Ok(kind)
}

/// The fact that a listing is in the state `held`, stated under `state`.
///
/// # Errors
/// The text's refusal.
pub fn stated(state: Uuid, held: &str) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(state, FactValue::text(held)?, Stance::Assert))
}

/// The command of `world` that moves the listing `unit` to the state `to`, stated under the world's attribute.
///
/// # Errors
/// The refusal of the command, or of the fact.
pub fn stepping(world: &World, unit: Uuid, to: &str) -> Result<Command, Failure> {
    Ok(world.command("moves a listing", Vec::new())?.changing(Changing::new(unit).stating(stated(world.attribute, to)?)))
}
