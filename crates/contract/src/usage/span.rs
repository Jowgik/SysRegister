//! Is what one span of the ledger folds to.

use crate::usage::totals::Totals;

/// What one span of the ledger folds to: its totals and the latest wake and pause at or before its end, each outer `None` when the
/// awake ledger is absent. Made only by `Segments::totals`; its fields are private, so no program outside the crate builds one.
#[derive(Debug)]
pub struct Span {
    pub(super) totals: Totals,
    pub(super) last_wake_at: Option<Option<i64>>,
    pub(super) last_pause_at: Option<Option<i64>>,
}
