//! A latency as the whole microseconds the wire shows.

use contract::refusal::Refusal;
use contract::wire;
use std::time::Duration;

/// A latency as whole microseconds.
pub(super) fn micros(took: Duration) -> Result<i64, Refusal> {
    let beyond = || Refusal::from(engine::refusal::Refusal::from(seal::refusal::Refusal::CountBeyondRange));
    wire::counted(usize::try_from(took.as_micros()).map_err(|_beyond| beyond())?)
}

/// The latency at percent `percent` of `sorted` by nearest rank: the smallest whose rank is at least `percent` of the count. None for
/// no latency.
pub(super) fn percentile(sorted: &[Duration], percent: usize) -> Result<Option<i64>, Refusal> {
    let beyond = || Refusal::from(engine::refusal::Refusal::from(seal::refusal::Refusal::CountBeyondRange));
    let rank = sorted.len().checked_mul(percent).ok_or_else(beyond)?.div_ceil(100);
    match rank.checked_sub(1).and_then(|place| sorted.get(place)) {
        Some(took) => Ok(Some(micros(*took)?)),
        None => Ok(None),
    }
}
