//! The read side of the store.

use crate::stored::cells::Cells;
use crate::stored::stored_row::Stored;
use base::mark::Read;

/// The read side of the store: a row read back, through its unit's own parsers. Only a row marked `Read` can be one, so a read
/// never gives a row the store writes.
pub trait Reads: Stored<Mark = Read> {
    /// The row read back, its cells read in the order of `Stored::columns`.
    ///
    /// # Errors
    /// The unit's refusal when a column is missing or read out of its place, null or of another kind, or holds a value its
    /// parser refuses.
    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal>;
}
