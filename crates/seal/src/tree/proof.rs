//! A leaf's path to a root.

use crate::count;
use crate::refusal::Refusal;

/// A leaf's path to a root: its place, the tree's size, and the sibling hashes from the bottom up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proof {
    pub(super) index: usize,
    pub(super) size: i64,
    pub(super) path: Vec<[u8; 32]>,
}

impl Proof {
    pub(super) fn within(index: usize, size: i64) -> Result<(), Refusal> {
        if index < count::length(size)? { Ok(()) } else { Err(Refusal::ProofIndexOutOfRange) }
    }

    /// A stored proof.
    ///
    /// # Errors
    /// `ProofIndexOutOfRange` when `index` is not below `size`.
    pub fn parse(index: usize, size: i64, path: Vec<[u8; 32]>) -> Result<Self, Refusal> {
        Self::within(index, size)?;
        Ok(Self { index, size, path })
    }

    /// The leaf's place among the table's leaves of the commit.
    #[must_use]
    pub const fn index(&self) -> usize {
        self.index
    }

    /// The count of leaves in the tree the proof is of.
    #[must_use]
    pub const fn size(&self) -> i64 {
        self.size
    }

    /// The sibling hashes, bottom up.
    #[must_use]
    pub fn path(&self) -> &[[u8; 32]] {
        &self.path
    }
}
