//! The equality of two values of one type.

use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::sealed::Sealed;
use base::decimal::Decimal;
use base::id::Uuid;

/// A type `equal` and `not_equal` are defined for: `equal` is its one equality, from how its operands stand, and `not_equal`
/// is the case `equal` refuses.
pub trait Equatable: Sealed {
    /// The operands are equal.
    fn equal(&self, other: &Self) -> Outcome;

    /// The operands differ.
    fn not_equal(&self, other: &Self) -> Outcome {
        match self.equal(other) {
            Outcome::Holds => Outcome::Refused(Refusal::MustDiffer),
            Outcome::Refused(_equal_refused) => Outcome::Holds,
        }
    }
}

impl Equatable for i64 {
    fn equal(&self, other: &Self) -> Outcome {
        Outcome::equal(self.cmp(other))
    }
}
impl Equatable for bool {
    fn equal(&self, other: &Self) -> Outcome {
        Outcome::equal(self.cmp(other))
    }
}
impl Equatable for str {
    fn equal(&self, other: &Self) -> Outcome {
        Outcome::equal(self.cmp(other))
    }
}
impl Equatable for [u8] {
    fn equal(&self, other: &Self) -> Outcome {
        Outcome::equal(self.cmp(other))
    }
}
impl Equatable for Uuid {
    fn equal(&self, other: &Self) -> Outcome {
        Outcome::equal(self.cmp(other))
    }
}
/// Two decimals are equal when their values are, whatever their scales: the order of `Decimal::compare` says so.
impl Equatable for Decimal {
    fn equal(&self, other: &Self) -> Outcome {
        Outcome::equal(self.compare(other))
    }
}
