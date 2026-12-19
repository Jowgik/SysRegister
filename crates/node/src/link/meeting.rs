//! A node a caller holds.

use base::id::Uuid;

/// A node a caller holds.
pub trait Meeting {
    /// The node's id.
    fn node(&self) -> Uuid;
}
