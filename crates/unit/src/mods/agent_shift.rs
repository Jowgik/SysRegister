//! What a mod does to an agent kind.

use crate::agent::Agent;
use crate::mods::change::Change;
use crate::mods::shifts::Shifts;
use crate::records::sealed::Faceted;
use std::collections::BTreeSet;

impl Shifts for Agent {
    fn shift(&self, base: &Self) -> BTreeSet<Change> {
        self.facets().shift(base.facets())
    }
}
