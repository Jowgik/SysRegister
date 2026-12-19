//! Is what one period of the ledger folds to.

use crate::usage::day_spans::day_spans;
use crate::usage::totals::Totals;
use std::io::Error;

/// One UTC day of a folded period, `[start_micros, end_micros)`: the whole day, or the part of it inside the period.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Day {
    /// Microseconds since 1970-01-01T00:00:00Z when the day's span starts.
    pub(crate) start_micros: i64,
    /// Microseconds since 1970-01-01T00:00:00Z when the day's span ends.
    pub(crate) end_micros: i64,
    /// What the day's span of the ledger sums to.
    pub(crate) totals: Totals,
}

/// What one period of the ledger folds to: its totals, its latest wake and pause, and its UTC days in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folded {
    /// What the whole period sums to.
    pub(crate) totals: Totals,
    /// The latest wake time at or before the end of the period; the outer `None` means the awake ledger is absent.
    pub(crate) last_wake_at: Option<Option<i64>>,
    /// The latest pause time at or before the end of the period; the outer `None` means the awake ledger is absent.
    pub(crate) last_pause_at: Option<Option<i64>>,
    /// Each UTC day of the period, from the day that holds its start, each folded alone.
    pub(crate) days: Vec<Day>,
}

impl Folded {
    /// A fold of no ledger over `[start_micros, end_micros)`: every meter unknown, of the period and of each of its days.
    ///
    /// # Errors
    /// As `day_spans`.
    pub fn unknown(start_micros: i64, end_micros: i64) -> Result<Self, Error> {
        let days = day_spans(start_micros, end_micros)?.into_iter().map(|(start, end)| Day { start_micros: start, end_micros: end, totals: Totals::unknown() }).collect();
        Ok(Self { totals: Totals::unknown(), last_wake_at: None, last_pause_at: None, days })
    }

    /// Bytes the sealer uploaded to the head store in the period, or `None` when the head store segment is absent, so the meter is
    /// unknown and never a zero.
    #[must_use]
    pub const fn head_store_bytes(&self) -> Option<u64> {
        self.totals.head_store_bytes
    }
}
