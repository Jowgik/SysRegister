//! How a count stands against the count it replaces.

use crate::membership::Count;
use crate::mods::change::Change;
use crate::mods::shifted::shift_by;
use std::collections::BTreeSet;

/// How a count stands against the count it replaces: the same, inside it (it allows less), around it (it allows more), or apart
/// from it (it allows less and more). One match over the two insides, so no pair of flags stands for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Against {
    /// Each holds the other.
    Same,
    /// The new count lies inside the old and not the old inside it.
    Tighter,
    /// The old count lies inside the new and not the new inside it.
    Looser,
    /// Neither lies inside the other.
    Apart,
}

impl Against {
    /// How `new` stands against `old`.
    pub(super) const fn of(new: &Count, old: &Count) -> Self {
        match (new.inside(old), old.inside(new)) {
            (true, true) => Self::Same,
            (true, false) => Self::Tighter,
            (false, true) => Self::Looser,
            (false, false) => Self::Apart,
        }
    }

    /// What it does to the old count: a tighter count tightens, a looser one loosens, one apart does both.
    pub(super) fn shift(self) -> BTreeSet<Change> {
        match self {
            Self::Same => shift_by([]),
            Self::Tighter => shift_by([Change::Tightens]),
            Self::Looser => shift_by([Change::Loosens]),
            Self::Apart => shift_by([Change::Tightens, Change::Loosens]),
        }
    }
}
