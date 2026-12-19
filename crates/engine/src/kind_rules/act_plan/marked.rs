//! Holds the units of one unique mark by the value each states.

use base::fact::FactValue;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};
use unit::unique::Comparison;

/// The units of one declaration by the value each states of one attribute the declaration marks unique. The key is the value's type
/// number and the bytes the mark's own comparison makes of it, the two things the judge's uniqueness check compares
/// (`WallKinds::unique_values`), so two values the check calls one stand under one key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marked {
    comparison: Comparison,
    units: BTreeMap<(i64, Vec<u8>), BTreeSet<Uuid>>,
}

impl Marked {
    /// The units of a mark compared by `comparison`, none yet.
    #[must_use]
    pub const fn by(comparison: Comparison) -> Self {
        Self { comparison, units: BTreeMap::new() }
    }

    /// Whether the units are keyed by `comparison`: a mark asked for under another comparison is not answered by these keys.
    #[must_use]
    pub fn is_by(&self, comparison: &Comparison) -> bool {
        self.comparison == *comparison
    }

    /// The key `value` stands under.
    fn key(&self, value: &FactValue) -> (i64, Vec<u8>) {
        (value.fact_type().number(), self.comparison.compared(value))
    }

    /// `unit` states `value`.
    pub fn states(&mut self, unit: Uuid, value: &FactValue) {
        let key = self.key(value);
        match self.units.entry(key) {
            std::collections::btree_map::Entry::Occupied(mut held) => {
                let _new = held.get_mut().insert(unit);
            }
            std::collections::btree_map::Entry::Vacant(first) => {
                let _set = first.insert(BTreeSet::from([unit]));
            }
        }
    }

    /// `unit` states `value` no more. The key goes with its last unit, so units kept act by act and units read again from the record
    /// are one value.
    pub fn leaves(&mut self, unit: Uuid, value: &FactValue) {
        let key = self.key(value);
        if let std::collections::btree_map::Entry::Occupied(mut held) = self.units.entry(key) {
            let _was = held.get_mut().remove(&unit);
            if held.get().is_empty() {
                let _emptied = held.remove();
            }
        }
    }

    /// The units that state a value the mark's comparison calls one with `value`, in the order of their ids.
    pub fn stating(&self, value: &FactValue) -> impl Iterator<Item = Uuid> + '_ {
        self.units.get(&self.key(value)).into_iter().flatten().copied()
    }
}
