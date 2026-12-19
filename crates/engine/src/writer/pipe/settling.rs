//! Whether every batch in flight has ended.

/// Whether every batch in flight has ended.
#[derive(Debug)]
pub enum Settling {
    /// Every batch in flight has ended.
    Settled,
    /// A batch in flight has not ended.
    Flying,
}
