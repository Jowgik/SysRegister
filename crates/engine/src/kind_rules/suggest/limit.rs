//! A count's two ends, as the version moved to declares them.

use unit::membership::{Count, Top};

/// A count's two ends, as the version moved to declares them: the fewest it allows and the most, or no most.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limit {
    pub(super) lowest: usize,
    pub(super) highest: Top,
}

impl Limit {
    /// The limit `count` declares.
    #[must_use]
    pub fn of(count: &Count) -> Self {
        Self { lowest: count.lowest(), highest: count.highest() }
    }

    /// The fewest the limit allows.
    #[must_use]
    pub const fn lowest(&self) -> usize {
        self.lowest
    }

    /// The most the limit allows, or that it has no most.
    #[must_use]
    pub fn highest(&self) -> Top {
        self.highest.clone()
    }
}
