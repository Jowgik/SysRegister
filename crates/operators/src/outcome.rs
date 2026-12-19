//! The outcome of an operator: it holds, or it is refused with the refusal it names. Never a bare boolean, so a caller cannot
//! drop the refusal's code.

use crate::refusal::Refusal;
use std::cmp::Ordering;

/// What an operator found.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub enum Outcome {
    /// The operands stand in the relation the operator names.
    Holds,
    /// They do not; the refusal is the operator's own.
    Refused(Refusal),
}

impl Outcome {
    /// The outcome of `equal` from how the operands stand: equal holds; below or above is refused `MustBeEqual`.
    pub const fn equal(order: Ordering) -> Self {
        match order {
            Ordering::Equal => Self::Holds,
            Ordering::Less | Ordering::Greater => Self::Refused(Refusal::MustBeEqual),
        }
    }
}
