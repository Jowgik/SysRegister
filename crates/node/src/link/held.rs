//! A unit a caller holds.

use crate::member::Member;

/// A unit a caller holds: it names the member it is. Made of an issued id inside a unit, never of a bare id.
pub trait Held {
    /// The member this unit is.
    fn member(&self) -> Member;
}
