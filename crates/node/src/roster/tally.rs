//! The last count of one node.

/// Where one node stands: the place of its last row and its count after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tally {
    pub(super) place: i64,
    pub(super) count: i64,
}

impl Tally {
    /// The place of the node's last row.
    #[must_use]
    pub const fn place(&self) -> i64 {
        self.place
    }

    /// The node's count after that row.
    #[must_use]
    pub const fn count(&self) -> i64 {
        self.count
    }

}
