//! What a commit wrote in one table.

use crate::count;
use crate::refusal::Refusal;

/// What a commit wrote in one table: how many leaves, and their Merkle root. The table is the key it is held under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub(super) count: i64,
    pub(super) root: [u8; 32],
}

impl Entry {
    /// The entry of a table: its leaf count and the Merkle root of those leaves.
    ///
    /// # Errors
    /// `CountNotPositive` when the count is below 1.
    pub fn of(count: i64, root: [u8; 32]) -> Result<Self, Refusal> {
        match count::parse(count) {
            Ok(held) => Ok(Self { count: held, root }),
            Err(refusal) => Err(refusal),
        }
    }

    /// How many leaves the commit wrote in the table.
    #[must_use]
    pub const fn count(&self) -> i64 {
        self.count
    }

    /// The Merkle root of those leaves.
    #[must_use]
    pub const fn root(&self) -> [u8; 32] {
        self.root
    }
}
