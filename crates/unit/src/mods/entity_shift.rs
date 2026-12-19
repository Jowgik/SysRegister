//! What a mod does to an entity kind.

use crate::mods::change::Change;
use crate::mods::shifted::Shifted;
use crate::mods::shifts::Shifts;
use crate::records::sealed::Faceted;
use crate::records::{Entity, Valued};
use std::collections::BTreeSet;

impl Shifts for Entity {
    fn shift(&self, base: &Self) -> BTreeSet<Change> {
        let mut shift = self.facets().shift(base.facets());
        shift.extend(self.links().shift(base.links()));
        match (base.value(), self.value()) {
            (Valued::Undeclared, Valued::Declared { .. }) => shift.make(Change::Adds),
            (Valued::Declared { .. }, Valued::Undeclared) => shift.make(Change::Tightens),
            (Valued::Undeclared, Valued::Undeclared) => {}
            (Valued::Declared { measures: theirs, .. }, Valued::Declared { measures: mine, .. }) => {
                if !mine.is_subset(theirs) {
                    shift.make(Change::Adds);
                }
                if !theirs.is_subset(mine) {
                    shift.make(Change::Tightens);
                }
            }
        }
        let opened = |was: &record::value::Permit, now: &record::value::Permit| matches!((was, now), (record::value::Permit::Refused, record::value::Permit::Allowed));
        if opened(base.sides().owe(), self.sides().owe()) || opened(base.sides().hold(), self.sides().hold()) {
            shift.make(Change::Loosens);
        }
        if opened(self.sides().owe(), base.sides().owe()) || opened(self.sides().hold(), base.sides().hold()) {
            shift.make(Change::Tightens);
        }
        shift
    }
}
