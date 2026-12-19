//! The front's time.

use contract::refusal::Refusal;
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) fn now() -> Result<std::time::Duration, Refusal> {
    SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_before_1970| Refusal::ClockBeforeEpoch)
}

/// The front's time in microseconds, as the engine holds times.
///
/// # Errors
/// `ClockBeforeEpoch` for a clock before 1970; `ClockBeyondRange` for one past an i64 of microseconds.
pub(crate) fn now_micros() -> Result<i64, Refusal> {
    i64::try_from(now()?.as_micros()).map_err(|_too_late| Refusal::ClockBeyondRange)
}
