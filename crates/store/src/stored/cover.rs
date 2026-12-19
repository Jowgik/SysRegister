//! Whether the writer makes a row's leaf.

/// Whether the engine's writer makes each row's leaf for its sealed table when it puts the row (`seal::row::leaf`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cover {
    /// The writer makes the row's leaf: the seal covers the table by the cells of its rows.
    Leaf,
    /// The seal reaches the rows by their key and covers them otherwise.
    Nothing,
}
