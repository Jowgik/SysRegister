//! The names of the columns many tables share, each written once (audit S17): a rename is made here and nowhere else.

/// The wall a row belongs to.
pub const WALL: &str = "wall";
/// The transaction that wrote a row.
pub const TX: &str = "tx_id";
/// A row's line within its transaction.
pub const LINE: &str = "line";
/// A row's leaf.
pub const LEAF: &str = "leaf";
/// A row's tag (design.md E4).
pub const TAG: &str = "row_tag";
