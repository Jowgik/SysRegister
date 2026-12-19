//! The wall's tree in memory.

use super::hashes::empty_hash;
use super::tree::Tree;
use crate::refusal::Refusal;
use std::collections::BTreeMap;

/// The wall's tree, in memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WallRoot {
    pub(super) tree: Tree,
    pub(super) units: BTreeMap<u128, [u8; 32]>,
    pub(super) empty: [u8; 32],
}

impl WallRoot {
    /// The tree of a wall that has no unit.
    ///
    /// # Errors
    /// The abstract unit's refusal from the hash.
    pub fn new() -> Result<Self, Refusal> {
        Ok(Self { tree: Tree::Empty, units: BTreeMap::new(), empty: empty_hash()? })
    }

    /// The root.
    #[must_use]
    pub const fn root(&self) -> [u8; 32] {
        self.tree.hash(self.empty)
    }

    /// How many units the tree holds.
    #[must_use]
    pub fn count(&self) -> usize {
        self.units.len()
    }
}
