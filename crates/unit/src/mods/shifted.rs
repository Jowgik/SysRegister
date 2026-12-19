//! The set of changes a mod makes to its kind.

use crate::mods::change::Change;
use std::collections::BTreeSet;

/// What a mod does to its kind: the set of its changes, any of adding, tightening and loosening. A mod with none changes
/// nothing.
pub trait Shifted {
    /// The mod makes `change` too: what a class states where it reads the finding of it.
    fn make(&mut self, change: Change);

    /// Whether the mod makes `change`.
    #[must_use]
    fn does(&self, change: Change) -> bool;

    /// What this and `other` do together: each change of either.
    #[must_use]
    fn joined(self, other: Self) -> Self;

    /// Whether the mod changes nothing.
    #[must_use]
    fn is_none(&self) -> bool;
}

impl Shifted for BTreeSet<Change> {
    fn make(&mut self, change: Change) {
        let _new = self.insert(change);
    }

    fn does(&self, change: Change) -> bool {
        self.contains(&change)
    }

    fn joined(mut self, other: Self) -> Self {
        self.extend(other);
        self
    }

    fn is_none(&self) -> bool {
        self.is_empty()
    }
}

/// The changes named, each made: what a case that is a change states, with no finding to weigh.
#[must_use]
pub fn shift_by<const N: usize>(changes: [Change; N]) -> BTreeSet<Change> {
    changes.into_iter().collect()
}
