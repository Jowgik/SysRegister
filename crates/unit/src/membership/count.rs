//! How many a rule allows on one side of one pair of states.

use crate::membership::top::Top;
use crate::refusal::Refusal;

/// How many, on one side of one pair of states: at least N, at most N, between N and M, or any. Declared, never assumed: `any`
/// is a count the developer states. Made only by its constructors, so a count never has a lower bound above its upper one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Count {
    pub(super) low: usize,
    pub(super) high: Top,
}

impl Count {
    /// Any number, declared.
    #[must_use]
    pub const fn any() -> Self {
        Self { low: 0, high: Top::Unbounded }
    }

    /// At least `low`.
    #[must_use]
    pub const fn at_least(low: usize) -> Self {
        Self { low, high: Top::Unbounded }
    }

    /// At most `high`.
    #[must_use]
    pub const fn at_most(high: usize) -> Self {
        Self { low: 0, high: Top::AtMost(high) }
    }

    /// Between `low` and `high`, both included; `between(n, n)` is exactly n.
    ///
    /// # Errors
    /// `CountImpossible` when `low` is above `high`.
    pub const fn between(low: usize, high: usize) -> Result<Self, Refusal> {
        if low > high { Err(Refusal::CountImpossible) } else { Ok(Self { low, high: Top::AtMost(high) }) }
    }

    /// The fewest the count allows.
    #[must_use]
    pub const fn lowest(&self) -> usize {
        self.low
    }

    /// The most the count allows, or that it has no upper bound.
    #[must_use]
    pub fn highest(&self) -> Top {
        self.high.clone()
    }
}
