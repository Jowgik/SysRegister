//! Where a cursor stands.

use crate::keyed::page::scalar::Scalar;

/// Where a cursor stands: on a unit that holds the ordered fact, at its value, or on one that does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// On a unit that holds the ordered fact, with this value.
    Held(Scalar),
    /// On a unit that holds no such fact.
    Lacking,
}
