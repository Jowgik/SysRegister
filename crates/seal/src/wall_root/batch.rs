//! The units one batch changed.

use super::changed::Changed;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeMap;

/// The units one batch changed: at least one, each once. A unit that changed twice in a batch is stated by its last hash
/// before the batch reaches the wall's root (`then`), so no order of changes inside a batch is left to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    first: Changed,
    rest: BTreeMap<Uuid, Changed>,
}

impl Batch {
    /// A batch of one changed unit.
    #[must_use]
    pub const fn of(first: Changed) -> Self {
        Self { first, rest: BTreeMap::new() }
    }

    /// Whether the batch names `unit`.
    fn names(&self, unit: Uuid) -> bool {
        self.first.unit == unit || self.rest.contains_key(&unit)
    }

    /// The same batch with one more changed unit: one act's changes, each unit once.
    ///
    /// # Errors
    /// `UnitRepeatedInBatch` when the batch already names that unit.
    pub fn and(mut self, changed: Changed) -> Result<Self, Refusal> {
        if self.names(changed.unit) {
            return Err(Refusal::UnitRepeatedInBatch);
        }
        let _new = self.rest.insert(changed.unit, changed);
        Ok(self)
    }

    /// This batch followed by `later`, the changes of a later act of the same batch of acts (design.md section 8: "One
    /// level-tree update and one root per batch"): a unit `later` names is stated by the hash `later` gives it, the last.
    #[must_use]
    pub fn then(mut self, later: &Self) -> Self {
        for changed in later.iter() {
            if self.first.unit == changed.unit {
                self.first = changed.clone();
            } else {
                let _earlier = self.rest.insert(changed.unit, changed.clone());
            }
        }
        self
    }

    /// Every changed unit: the first given, then the rest by id.
    pub fn iter(&self) -> impl Iterator<Item = &Changed> {
        std::iter::once(&self.first).chain(self.rest.values())
    }
}
