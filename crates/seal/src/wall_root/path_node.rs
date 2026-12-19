//! One node of the tree that a batch changed.

/// One node of the tree that a batch changed: its level (0 for a unit's leaf, the level where its ids part for a branch), its
/// place at that level (a leaf's unit's whole id, a branch's ids' bits above its level) and its hash.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Node {
    pub(super) level: u32,
    pub(super) place: u128,
    pub(super) hash: [u8; 32],
}

impl Node {
    /// The level: 0 for a leaf, the level where its ids part for a branch.
    #[must_use]
    pub const fn level(&self) -> u32 {
        self.level
    }

    /// The place at the level: a leaf's unit's id, a branch's ids' bits above its level.
    #[must_use]
    pub const fn place(&self) -> u128 {
        self.place
    }

    /// The hash.
    #[must_use]
    pub const fn hash(&self) -> [u8; 32] {
        self.hash
    }
}
