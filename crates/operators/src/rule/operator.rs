//! The closed set of operators.

use crate::refusal::Refusal;

/// The operators, a closed set. Each is defined per type in `compare` and `span`, and which types take which operator is
/// `Rule::declared`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operator {
    /// The operands are equal.
    Equal,
    /// The operands differ.
    NotEqual,
    /// The left is below the right.
    LessThan,
    /// The left is below the right or equal to it.
    LessThanOrEqual,
    /// The left is above the right.
    GreaterThan,
    /// The left is above the right or equal to it.
    GreaterThanOrEqual,
    /// The left is within the bounds on the right, both included.
    Between,
    /// Two spans share a moment or an amount.
    Overlaps,
    /// Two spans share nothing.
    Disjoint,
    /// A span holds a span, or a point.
    Contains,
    /// Two spans meet end to start.
    Adjacent,
    /// A yes or no implies another: no on the left holds whatever the right is.
    Implies,
}

base::numbered!(
    Operator, number, Refusal::OperatorUnknown | SentOperatorUnknown,
    Equal = 1, NotEqual = 2, LessThan = 3, LessThanOrEqual = 4, GreaterThan = 5, GreaterThanOrEqual = 6, Between = 7,
    Overlaps = 8, Disjoint = 9, Contains = 10, Adjacent = 11, Implies = 13
);
