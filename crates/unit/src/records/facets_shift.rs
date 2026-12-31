//! What the facets of a mod do to those of its kind.

use crate::mods::{Change, Shifted};
use crate::records::describes::Describes;
use crate::records::facets::Facets;
use std::collections::BTreeSet;

impl Facets {
    /// What these facets do to `base`: a new fact, state or step into a state the kind does not name already adds; a step between
    /// states the kind names already allows more; a dropped fact or step allows less; a rule added allows less and one dropped
    /// allows more; a fact marked the other way, or another state attribute or first state, allows both more and less.
    pub(crate) fn shift(&self, base: &Self) -> BTreeSet<Change> {
        let mut shift = self.marks_shift(base);
        if self.state != base.state || self.first != base.first {
            shift.make(Change::Tightens);
            shift.make(Change::Loosens);
        }
        if self.business_date != base.business_date {
            shift.make(Change::Tightens);
            shift.make(Change::Loosens);
        }
        for (from, to) in self.steps().filter(|(from, to)| !base.steps_to(from, to)) {
            if base.names_state(from) && base.names_state(to) {
                shift.make(Change::Loosens);
            } else {
                shift.make(Change::Adds);
            }
        }
        if base.steps().any(|(from, to)| !self.steps_to(from, to)) {
            shift.make(Change::Tightens);
        }
        if self.steps.keys().any(|state| !base.names_state(state)) {
            shift.make(Change::Adds);
        }
        // A key newly unique tightens; one no longer unique loosens; a comparison changed on the same ordered facts neither adds
        // nor drops the rule, so it does both, since the version no longer admits every act the one before it did and admits some
        // it did not. A key whose facts changed order is one key dropped and one added, both.
        for key in &self.unique {
            if base.unique.iter().any(|before| before == key) {
                continue;
            }
            if base.unique.iter().any(|before| before.same_attributes(key)) {
                shift.make(Change::Tightens);
                shift.make(Change::Loosens);
            } else {
                shift.make(Change::Tightens);
            }
        }
        for key in &base.unique {
            if self.unique.iter().any(|after| after == key) {
                continue;
            }
            if !self.unique.iter().any(|after| after.same_attributes(key)) {
                shift.make(Change::Loosens);
            }
        }
        // A fixed fact added tightens and dropped loosens; a final state marked tightens and unmarked loosens.
        if self.fixed.iter().any(|attribute| !base.fixed.contains(attribute)) {
            shift.make(Change::Tightens);
        }
        if base.fixed.iter().any(|attribute| !self.fixed.contains(attribute)) {
            shift.make(Change::Loosens);
        }
        if self.final_states.iter().any(|state| !base.final_states.contains(state)) {
            shift.make(Change::Tightens);
        }
        if base.final_states.iter().any(|state| !self.final_states.contains(state)) {
            shift.make(Change::Loosens);
        }
        if !self.rules.within(&base.rules) {
            shift.make(Change::Tightens);
        }
        if !base.rules.within(&self.rules) {
            shift.make(Change::Loosens);
        }
        shift
    }
}
