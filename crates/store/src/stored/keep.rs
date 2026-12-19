//! Whether the writer keeps a row's cells.

/// Whether the engine's writer keeps a row's cells, by its key, for the commit's reach.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Keep {
    /// The cells are kept: the transaction, its actions and the versions of its nodes.
    Cells,
    /// The cells are not kept.
    Nothing,
}
