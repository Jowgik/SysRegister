//! Whether every version's leaf among some changes recomputes.

/// Whether every version's leaf among some changes recomputes from its row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recomputes {
    /// Every one does.
    Every,
    /// At least one does not, or a unit's leaf the tree goes on from is one a run stored.
    NotEvery,
}

impl Recomputes {
    /// Whether every leaf of both recomputes.
    pub(super) const fn and(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::Every, Self::Every) => Self::Every,
            (Self::NotEvery, Self::Every | Self::NotEvery) | (Self::Every, Self::NotEvery) => Self::NotEvery,
        }
    }
}
