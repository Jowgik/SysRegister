//! What some transactions changed of the wall's tree.

use super::recomputes::Recomputes;
use base::id::Uuid;
use std::collections::BTreeMap;

/// What one or more transactions changed of the wall's tree, as their rows give it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changes {
    /// Whether every version's leaf recomputes from its row.
    pub(super) whole: Recomputes,
    /// Each unit changed, by the leaf of its last version among them: empty when no transaction among them made a version.
    pub(super) units: BTreeMap<Uuid, [u8; 32]>,
    /// The path nodes stored under them, each row once, in order: level, place and hash. A node stored twice stays twice, so a
    /// row added again exactly is a path that is not the one the units give.
    pub(super) stored: Vec<(i64, u128, [u8; 32])>,
}

impl Changes {
    /// These changes followed by `later`'s: a unit `later` changed is held at the leaf `later` gives it.
    pub(super) fn absorb(&mut self, later: Self) {
        self.whole = self.whole.and(&later.whole);
        self.units.extend(later.units);
        self.stored.extend(later.stored);
        self.stored.sort_unstable();
    }
}
