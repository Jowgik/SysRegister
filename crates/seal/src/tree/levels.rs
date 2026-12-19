//! The tree kept level by level.

use super::hashes::{leaf_hash, node_hash};
use crate::leaves::{Leaves, Level};
use crate::refusal::Refusal;

/// The tree over a list of leaves, kept level by level so any leaf's path can be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    pub(super) below: Vec<Leaves>,
    root: [u8; 32],
    pub(super) size: i64,
}

impl Tree {
    /// The tree over `leaves`, in the order given.
    ///
    /// # Errors
    /// `CountBeyondRange` for a list too long to count; the abstract unit's refusal from the hash.
    pub fn build(leaves: &Leaves) -> Result<Self, Refusal> {
        let size = leaves.count()?;
        let mut level = leaves.map(leaf_hash)?;
        let mut below = Vec::new();
        loop {
            let above = level.above(node_hash)?;
            match above {
                Level::Above(next) => {
                    below.push(level);
                    level = next;
                }
                Level::Root => return Ok(Self { below, root: level.first(), size }),
            }
        }
    }

    /// The root.
    #[must_use]
    pub const fn root(&self) -> [u8; 32] {
        self.root
    }

    /// How many leaves the tree holds.
    #[must_use]
    pub const fn size(&self) -> i64 {
        self.size
    }
}
