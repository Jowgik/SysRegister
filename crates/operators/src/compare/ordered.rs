//! The order of two values of one type.

use super::equatable::Equatable;
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use base::decimal::Decimal;
use base::id::Uuid;
use std::cmp::Ordering;

/// A type with an order: `order` is its one order, and the four order operators and `between` are its own.
pub trait Ordered: Equatable {
    /// How the value stands to another.
    fn order(&self, other: &Self) -> Ordering;

    /// The left is below the right.
    fn less_than(&self, other: &Self) -> Outcome {
        match self.order(other) {
            Ordering::Less => Outcome::Holds,
            Ordering::Equal | Ordering::Greater => Outcome::Refused(Refusal::MustBeLess),
        }
    }

    /// The left is below the right or equal to it.
    fn less_than_or_equal(&self, other: &Self) -> Outcome {
        match self.order(other) {
            Ordering::Less | Ordering::Equal => Outcome::Holds,
            Ordering::Greater => Outcome::Refused(Refusal::MustBeLessOrEqual),
        }
    }

    /// The left is above the right.
    fn greater_than(&self, other: &Self) -> Outcome {
        match self.order(other) {
            Ordering::Greater => Outcome::Holds,
            Ordering::Less | Ordering::Equal => Outcome::Refused(Refusal::MustBeGreater),
        }
    }

    /// The left is above the right or equal to it.
    fn greater_than_or_equal(&self, other: &Self) -> Outcome {
        match self.order(other) {
            Ordering::Greater | Ordering::Equal => Outcome::Holds,
            Ordering::Less => Outcome::Refused(Refusal::MustBeGreaterOrEqual),
        }
    }

    /// The value is within `low` and `high`, both included. Bounds that run backwards are refused as `BoundsNotAscending`, not
    /// as an outside value, so the refusal names the fault.
    fn between(&self, low: &Self, high: &Self) -> Outcome {
        match low.order(high) {
            Ordering::Greater => Outcome::Refused(Refusal::BoundsNotAscending),
            Ordering::Less | Ordering::Equal => match (low.order(self), self.order(high)) {
                (Ordering::Less | Ordering::Equal, Ordering::Less | Ordering::Equal) => Outcome::Holds,
                (Ordering::Greater, Ordering::Less | Ordering::Equal | Ordering::Greater) | (Ordering::Less | Ordering::Equal, Ordering::Greater) => Outcome::Refused(Refusal::MustBeBetween),
            },
        }
    }
}

impl Ordered for i64 {
    fn order(&self, other: &Self) -> Ordering {
        self.cmp(other)
    }
}
impl Ordered for str {
    fn order(&self, other: &Self) -> Ordering {
        self.cmp(other)
    }
}
impl Ordered for [u8] {
    fn order(&self, other: &Self) -> Ordering {
        self.cmp(other)
    }
}
impl Ordered for Uuid {
    fn order(&self, other: &Self) -> Ordering {
        self.cmp(other)
    }
}
/// A decimal is ordered by its value at any two scales, exact: `Decimal::compare`, the one order of a decimal.
impl Ordered for Decimal {
    fn order(&self, other: &Self) -> Ordering {
        self.compare(other)
    }
}
