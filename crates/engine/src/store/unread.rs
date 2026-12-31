//! A stored row its unit refused to read.

use crate::refusal::Refusal;
use base::refusal::Refusal as UnitRefusal;
use store::stored::{self, Cell};

/// A row as it was stored that its unit refused to read: its cells, in the order of its row type's columns and then the column
/// its select carried after them (`Work::select_carrying`), and the refusal that says why.
#[derive(Debug)]
pub struct Unread {
    pub(super) cells: Vec<Cell>,
    pub(super) own: usize,
    pub(super) refusal: Refusal,
}

/// Rows selected without their tags checked (`Work::select_readable`).
#[derive(Debug)]
pub struct Readable<S> {
    /// The rows their unit read.
    pub(crate) read: Vec<S>,
    /// The rows their unit refused, as they were stored.
    pub(crate) unread: Vec<Unread>,
}

impl Unread {
    /// Why its unit refused to read the row, taken: the one door to the refusal.
    #[must_use]
    pub(crate) fn into_refusal(self) -> Refusal {
        self.refusal
    }

    /// The cell the select carried after the row's own cells, read as the column `carried` names: its place is the one after
    /// the row's own columns, so it is read by no search.
    ///
    /// # Errors
    /// `StoredColumnMissing` when the select carried no column after the row's own.
    pub(crate) fn carried<C: PartialEq>(&self, carried: C) -> Result<stored::Row<'_, C>, UnitRefusal> {
        Ok(stored::Row::of(vec![carried], self.cells.get(self.own..).ok_or(UnitRefusal::StoredColumnMissing)?))
    }
}
