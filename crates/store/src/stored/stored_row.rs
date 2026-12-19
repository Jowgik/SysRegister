//! What a row type a unit stores states.

use crate::stored::cell::Cell;
use crate::stored::sealing::Sealing;
use base::refusal::Refusal;
use sea_query::{Iden, TableCreateStatement};

/// A row a unit stores, lent or read: its table, its columns and its cells, each typed. The shape holds for a row of either
/// mark; only a lent row is written (`Lends`) and only a read row is read back (`Reads`), so a row read back, or one made
/// from raw parts by a reading constructor, is never one the store writes (founder, 2026-11-14: "FIX THEM", break 7).
pub trait Stored: Sized {
    /// Whether the row is lent by its atom or read back: `base::mark::Lent` or `base::mark::Read`, the row type's parameter.
    type Mark;

    /// The refusal this unit gives: it holds the abstract unit's whole, so a stored value the unit's own parser refuses
    /// (a custom key, a reason, a version number) is read back as that parser's refusal, never as a stand-in.
    type Refusal: From<Refusal> + std::fmt::Debug;

    /// The unit's names for this table's columns: an enum, so no column is named by loose text, and a column is told from
    /// another by its case, never by its name, and found among the row's columns by its case as a key.
    type Column: Iden + Clone + Eq + std::hash::Hash + 'static;

    /// Whether and how the seal reaches the rows: stated by the type, never looked up by the table's name.
    const SEALING: Sealing<Self::Column>;

    /// The table, built by sea-query: columns, keys, unique indexes, checks.
    fn table() -> TableCreateStatement;

    /// The row's columns, in the order of `cells`.
    fn columns() -> Vec<Self::Column>;

    /// The row's values, in the order of `columns`.
    ///
    /// # Errors
    /// A refusal when a value cannot be stored.
    fn cells(&self) -> Result<Vec<Cell>, Refusal>;
}
