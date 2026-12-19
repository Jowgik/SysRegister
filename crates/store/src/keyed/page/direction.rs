//! Which way an order runs.

/// Which way an order runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Direction {
    /// The least value first, a tie by the least unit.
    Rising,
    /// The greatest value first, a tie by the greatest unit: the exact reverse of `Rising`.
    Falling,
}
