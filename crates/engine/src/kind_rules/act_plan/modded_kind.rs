//! Gives the kind a unit is held to: the version in force its kind property names, as the unit's own mod modifies it.

use crate::kind_rules::kinds::{Held, HeldKind};
use crate::kind_rules::refusal::Rule;
use record::start::Under;
use std::borrow::Cow;
use unit::shelf::{Class, Stored};

/// The kind a unit under the kind property `under` is held to, given `in_force`, the version in force of the kind it names: that
/// version for a unit with no mod; for a modded unit, the kind as its mod modifies it, the mod's body read by the class of `in_force`
/// at the version the unit is realized under (unit/src/mods.rs: "the body the unit is held to instead").
///
/// # Errors
/// `Rule::Unit` with the mod's own refusal: `ClassUnknown`, `ClassMismatch` for a mod of another class than the kind in force, the
/// class's refusal of a body that does not read, or `Unsatisfiable`.
pub fn modding<'k>(under: &Under, in_force: &'k Held) -> Result<Cow<'k, Held>, Rule> {
    let record::start::Modding::Modded(modded) = under.modding() else { return Ok(Cow::Borrowed(in_force)) };
    let (class, body, name, version) = (modded.class(), modded.body(), under.name(), under.version());
    if Class::from_number(class).map_err(Rule::Unit)? != in_force.class() {
        return Err(Rule::Unit(unit::refusal::Refusal::ClassMismatch));
    }
    let stored = Stored::of(class, name, version, body).map_err(Rule::Unit)?;
    let held = match (in_force, stored) {
        (Held::Agent(_), Stored::Agent(read)) => Held::Agent(read),
        (Held::Entity(_), Stored::Entity(read)) => Held::Entity(read),
        (Held::Membership(_), Stored::Membership(read)) => Held::Membership(read),
        (Held::Operation(_), Stored::Operation(read)) => Held::Operation(read),
        (Held::Transaction(_), Stored::Transaction(read)) => Held::Transaction(read),
        (Held::Agent(_) | Held::Entity(_) | Held::Membership(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_), Stored::Agent(_) | Stored::Entity(_) | Stored::Membership(_) | Stored::Operation(_) | Stored::Transaction(_) | Stored::Trigger(_)) => {
            return Err(Rule::Unit(unit::refusal::Refusal::ClassMismatch));
        }
    };
    Ok(Cow::Owned(held))
}
