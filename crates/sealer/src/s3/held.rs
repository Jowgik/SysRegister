//! What the store holds at one number of a wall.

use seal::head::SignedHead;

/// What the store holds at one number of a wall.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Held {
    /// No head is written at that number.
    Absent,
    /// The signed head written at that number.
    Present(SignedHead),
}
