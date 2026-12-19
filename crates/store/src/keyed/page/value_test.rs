//! What a filter asks of a fact's current value.

use std::ops::Bound;

/// What a filter asks of a fact's current value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Test {
    /// A whole number between two bounds, each included, excluded or none: an equal, a less than, a greater than or a between.
    Whole {
        /// The low bound.
        low: Bound<i64>,
        /// The high bound.
        high: Bound<i64>,
    },
    /// A yes or no equal to this.
    Flag(bool),
    /// A text equal to this, byte for byte.
    Words(String),
}
