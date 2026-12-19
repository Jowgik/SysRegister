//! A table the seal covers by the cells of its rows.

use super::hangs::Hangs;
use crate::refusal::Refusal;
use seal::row::Row as _;

/// A table the seal covers by the cells of its rows (`seal::row::Row::leaf_in`).
pub(super) trait Covered: Hangs {
    /// The row's leaf: the one formula over the table and the row's cells.
    fn leaf(&self) -> Result<[u8; 32], Refusal> {
        self.leaf_in(Self::sealed())
    }
}
