//! The folds an operand can name.

use crate::refusal::Refusal;

/// What is folded over the members' facts: the sum, the lowest or the highest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fold {
    /// The sum of the facts, in checked arithmetic; nothing to sum is 0.
    Sum,
    /// The lowest of the facts; no member refuses.
    Minimum,
    /// The highest of the facts; no member refuses.
    Maximum,
    /// How many different values the facts hold; none is 0.
    Distinct,
}

base::numbered!(Fold, number, Refusal::FoldUnknown | SentFoldUnknown, Sum = 1, Minimum = 2, Maximum = 3, Distinct = 4);
