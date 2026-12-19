//! A count compared with another count.

use crate::membership::count::Count;
use crate::membership::top::Top;

impl Count {
    /// Whether every number this count allows is allowed by `other`.
    #[must_use]
    pub const fn inside(&self, other: &Self) -> bool {
        let top = match (&self.high, &other.high) {
            (Top::Unbounded | Top::AtMost(_), Top::Unbounded) => true,
            (Top::Unbounded, Top::AtMost(_bounded)) => false,
            (Top::AtMost(mine), Top::AtMost(theirs)) => *mine <= *theirs,
        };
        self.low >= other.low && top
    }
}
