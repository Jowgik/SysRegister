//! A row as the store decoded it.

use crate::stored::cell::Cell;
use base::refusal::Refusal;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A row as the store decoded it: its cells in the order of its row type's columns (`Stored::columns`, the one owner of a
/// row's order), each a value of the kind its column is stored as (`Bytes`, `Int`, `Flag`, `Text`) or its stated absence
/// (`Absent` of that kind). The engine selects a row's columns in that order (`engine::store::Prepared`), so a cell's place
/// is its column's place and no column's name is read back. A reader reads the cells in that order, each read naming the
/// column it reads: the cell read is the next one, and a column named out of its place, or past the row's end, is
/// `StoredColumnMissing`; no cell is searched for. Each cell reads itself (`Cell::held`): an absence where a value belongs is
/// `StoredNull`, and a cell of another kind than asked, or a cell the store never decodes (`Id`, `Time`, `Leaf`), is
/// `StoredKindMismatch`; bytes for an id that are not 16 are `StoredIdNotSixteenBytes`.
#[derive(Debug)]
pub struct Row<'r, C> {
    columns: Vec<C>,
    cells: &'r [Cell],
    /// The place of the next cell: the reader's place in the row, moved by each read. Atomic so the row stays `Sync`, as the
    /// compile proof holds every public type; one reader reads it at a time.
    next: AtomicUsize,
}

impl<'r, C: PartialEq> Row<'r, C> {
    /// The row of `cells`, read in the order of `columns`: a row type's `Stored::columns()`, or the columns the engine selected
    /// after them.
    #[must_use]
    pub const fn of(columns: Vec<C>, cells: &'r [Cell]) -> Self {
        Self { columns, cells, next: AtomicUsize::new(0) }
    }

    /// The next cell, when `column` is the column at its place.
    pub(super) fn next_of(&self, column: &C) -> Result<&'r Cell, Refusal> {
        let at = self.next.load(Ordering::Relaxed);
        match (self.columns.get(at), self.cells.get(at)) {
            (Some(own), Some(cell)) if own == column => {
                self.next.store(at.checked_add(1).ok_or(Refusal::StoredColumnMissing)?, Ordering::Relaxed);
                Ok(cell)
            }
            (Some(_) | None, Some(_) | None) => Err(Refusal::StoredColumnMissing),
        }
    }
}
