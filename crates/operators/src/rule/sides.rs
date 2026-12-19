//! What the right side of a rule can be.

use crate::value::Value;

/// The right side of a rule: one operand, or the two bounds of `between`.
#[derive(Debug, Clone)]
pub enum Sides<'a> {
    /// One operand.
    One,
    /// The low and the high bound.
    Bounds(&'a Value, &'a Value),
}
