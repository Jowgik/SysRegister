//! Gives the kind a pin holds its unit to.

use crate::kind_rules::act_plan::{modding, within};
use crate::kind_rules::kinds::held::Held;
use crate::kind_rules::kinds::held_kind::HeldKind;
use crate::kind_rules::kinds::wall_kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use record::start::Under;
use std::borrow::Cow;

impl WallKinds {
    /// The latest version of `name` a unit may start or change under, when it is one: a version a wall moved to, or one the act being
    /// written declares.
    pub(super) fn usable(&self, name: &str) -> Result<&Held, Rule> {
        match self.in_force.get(name) {
            Some(kept) if kept.usable() => Ok(&kept.held),
            Some(_) | None => Err(Rule::UnitOfNoKindInForce),
        }
    }

    /// The kind a pin holds its unit to, for the judge: the kind of that name in force, held at a version no higher than the one in
    /// force (`within`), as the unit's own mod modifies it when the pin carries one (`modding`).
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` for a kind no version of which is in force, or that a project declared and never moved to, or a pin outside
    /// it; the refusal of `modding`.
    pub(crate) fn resolved(&self, pin: &Under) -> Result<Cow<'_, Held>, Rule> {
        let held = self.usable(pin.name())?;
        within(pin, held.version())?;
        modding(pin, held)
    }
}
