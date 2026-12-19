//! The write side of the store.

use crate::stored::insert::Insert;
use crate::stored::stored_row::Stored;
use base::mark::Lent;
use base::refusal::Refusal;

/// The write side of the store: a row its atom lends. Only a row marked `Lent` can be one, so the insert of a read row does not
/// compile:
///
/// ```compile_fail,E0277
/// fn refused(row: &record::state::VersionRow<base::mark::Read>) {
///     let _never = store::stored::Lends::insert(row);
/// }
/// ```
pub trait Lends: Stored<Mark = Lent> {
    /// The insert of this row, built by sea-query, with the slot of its tag last (`Insert`).
    ///
    /// # Errors
    /// `StatementNoTable` when the unit's table has no name; `StatementMismatch` when the row's columns and values differ in
    /// number.
    fn insert(&self) -> Result<Insert, Refusal> {
        Insert::of(std::slice::from_ref(self))
    }

    /// The insert of `rows`, each with its tag's slot after its values (`Insert`).
    ///
    /// # Errors
    /// As `insert`; `StatementMismatch` for no rows.
    fn batch(rows: &[Self]) -> Result<Insert, Refusal> {
        Insert::of(rows)
    }
}
