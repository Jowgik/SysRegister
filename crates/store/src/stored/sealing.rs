//! Whether the seal reaches a table's rows.

use crate::stored::reach::Reach;

/// Whether the seal reaches a table's rows: the one answer each row type states (`Stored::SEALING`), so the writer reads it from
/// the type and never looks a table up by its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sealing<C> {
    /// The table is outside the sealed record (the seal's own blocks, the attempts, the wall's root paths).
    Outside,
    /// The seal reaches the rows as the row type's `Reaches::REACH` states.
    Reached(Reach<C>),
}
