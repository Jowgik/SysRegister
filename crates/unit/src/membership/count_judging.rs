//! A held number judged by a count.

use crate::membership::count::Count;
use crate::membership::top::Top;

impl Count {
    /// Whether `held` is not above the upper bound.
    #[must_use]
    pub const fn within_top(&self, held: usize) -> bool {
        match self.high {
            Top::Unbounded => true,
            Top::AtMost(high) => held <= high,
        }
    }

    /// Whether `held` is both at least the lower bound and not above the upper one.
    #[must_use]
    pub const fn holds(&self, held: usize) -> bool {
        held >= self.low && self.within_top(held)
    }
}
