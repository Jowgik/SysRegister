//! What a mod does to a transaction kind.

use crate::mods::change::Change;
use crate::mods::shifted::Shifted;
use crate::mods::shifts::Shifts;
use crate::records::Describes;
use crate::transactions::Transaction;
use std::collections::BTreeSet;

impl Shifts for Transaction {
    fn shift(&self, base: &Self) -> BTreeSet<Change> {
        let mut shift = self.marks_shift(base);
        if !base.effects().is_subset(self.effects()) {
            shift.make(Change::Tightens);
        }
        if !self.effects().is_subset(base.effects()) {
            shift.make(Change::Loosens);
        }
        shift
    }
}
