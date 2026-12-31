//! A latency as the whole microseconds the wire shows.

use contract::refusal::Refusal;
use contract::wire::{self, count::beyond_range};
use std::time::Duration;

/// A latency as whole microseconds.
pub(super) fn micros(took: Duration) -> Result<i64, Refusal> {
    wire::counted(usize::try_from(took.as_micros()).map_err(|_beyond| beyond_range())?)
}

/// The latency at percent `percent` of `sorted` by nearest rank: the smallest whose rank is at least `percent` of the count. None for
/// no latency.
pub(super) fn percentile(sorted: &[Duration], percent: usize) -> Result<Option<i64>, Refusal> {
    let rank = sorted.len().checked_mul(percent).ok_or_else(beyond_range)?.div_ceil(100);
    match rank.checked_sub(1).and_then(|place| sorted.get(place)) {
        Some(took) => Ok(Some(micros(*took)?)),
        None => Ok(None),
    }
}
