//! A wall's unproven attempts not yet written.

use base::id::Uuid;
use std::collections::BTreeMap;
use trigger::refusal::Refusal as TriggerRefusal;

/// One refusal's attempts since the row before: how many, and the first and the last time. Made only by `Attempts::count`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tally {
    pub(super) count: i64,
    pub(super) first: i64,
    pub(super) last: i64,
}

/// A wall's unproven attempts not yet written, by refusal: the writer's memory of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attempts {
    pub(super) wall: Uuid,
    pub(super) counts: BTreeMap<TriggerRefusal, Tally>,
}

impl Attempts {
    /// No attempt counted yet, at `wall`.
    #[must_use]
    pub(crate) const fn none(wall: Uuid) -> Self {
        Self { wall, counts: BTreeMap::new() }
    }

    /// Whether no attempt waits to be written.
    #[must_use]
    pub(crate) fn is_empty(&self) -> bool {
        self.counts.is_empty()
    }
}
