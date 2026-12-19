//! What a mod does to an operation kind.

use crate::mods::change::Change;
use crate::mods::shifted::Shifted;
use crate::mods::shifts::Shifts;
use crate::operations::{Bound, Operation};
use crate::records::Describes;
use std::collections::BTreeSet;

impl Shifts for Operation {
    /// A parameter added adds and tightens (a call must give one more argument); one dropped or retyped tightens, for a call that
    /// gives it is refused, and loosens, for a call needs less or other; a step added adds and one dropped tightens (the operation does
    /// less); another grant is both; a time guard added tightens and one dropped loosens.
    fn shift(&self, base: &Self) -> BTreeSet<Change> {
        let mut shift = self.marks_shift(base);
        if self.typed().keys().any(|name| !base.typed().contains_key(name)) {
            shift.make(Change::Adds);
            shift.make(Change::Tightens);
        }
        let dropped_parameter = base.typed().keys().any(|name| !self.typed().contains_key(name));
        let retyped = base.typed().iter().any(|(name, held)| self.typed().get(name).is_some_and(|now| now != held));
        if dropped_parameter || retyped || self.grant() != base.grant() {
            shift.make(Change::Tightens);
            shift.make(Change::Loosens);
        }
        let (mine, theirs): (BTreeSet<&Bound>, BTreeSet<&Bound>) = (self.steps().iter().collect(), base.steps().iter().collect());
        if !mine.is_subset(&theirs) {
            shift.make(Change::Adds);
        }
        if !theirs.is_subset(&mine) {
            shift.make(Change::Tightens);
        }
        if !self.guards().within(base.guards()) {
            shift.make(Change::Tightens);
        }
        if !base.guards().within(self.guards()) {
            shift.make(Change::Loosens);
        }
        shift
    }
}
