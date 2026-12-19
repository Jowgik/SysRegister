//! The implication of one yes or no by another.

use super::equatable::Equatable;
use crate::outcome::Outcome;
use crate::refusal::Refusal;

/// A type `implies` is defined for: a yes or no, the only type that is true or false.
pub trait Logical: Equatable + Clone {
    /// Whether the value is yes.
    fn holds(self) -> bool;

    /// The left implies the right: a left that is no holds whatever the right is; a left that is yes holds only with a right
    /// that is yes.
    fn implies(self, right: Self) -> Outcome {
        match (self.holds(), right.holds()) {
            (true, false) => Outcome::Refused(Refusal::MustImply),
            (false, false | true) | (true, true) => Outcome::Holds,
        }
    }
}

impl Logical for bool {
    fn holds(self) -> bool {
        self
    }
}
