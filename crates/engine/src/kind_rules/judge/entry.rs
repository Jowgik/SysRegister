//! Holds how an act enters to the access of each kind it changes.

use crate::kind_rules::act_plan::{ActPlan, Entrance};
use crate::kind_rules::kinds::{HeldKind, WallKinds};
use crate::kind_rules::refusal::Rule;

impl WallKinds {
    /// The entry level of the act against the access of each kind it changes (design.md 4.4, for every unit kind): an act that enters by a
    /// primitive (start, state, retract, join, leave) and changes a unit of a closed kind, or touches a node of a closed membership kind
    /// or one of its members, is refused. An act that calls an operation, or is the founding, enters by an operation, which the writer
    /// has expanded (design.md 4.2), so it passes. A unit the act only moves value to or from is not changed by a primitive of the five.
    /// Each kind answers for itself (`Held::primitive`); a unit the act states facts of that is pinned to no kind is refused
    /// `UnitWithoutKind`, the cause `owned` gives it too.
    pub(super) fn entry(&self, act: &ActPlan) -> Result<(), Rule> {
        match act.entrance() {
            Entrance::Founding | Entrance::Calling(_) => return Ok(()),
            Entrance::Primitive => {}
        }
        for (unit, _facts, _began) in act.stated() {
            self.resolved(act.pin_of(unit).ok_or(Rule::UnitWithoutKind)?)?.primitive()?;
        }
        for block in act.blocks() {
            self.resolved(block.pin())?.primitive()?;
        }
        Ok(())
    }
}
