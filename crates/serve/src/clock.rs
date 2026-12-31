//! The front's time, read from the machine's clock (`base::time::System`), each time it cannot hold the front's own refusal.

use base::time::{Clock as _, System, Unread};
use contract::refusal::Refusal;
use std::time::Duration;

/// The front's refusal of a time its clock could not give.
const fn refused(unread: &Unread) -> Refusal {
    match unread {
        Unread::BeforeEpoch(_by) => Refusal::ClockBeforeEpoch,
        Unread::BeyondRange => Refusal::ClockBeyondRange,
    }
}

/// The front's time since 1970-01-01T00:00:00Z.
///
/// # Errors
/// `ClockBeforeEpoch` for a clock before 1970.
pub(crate) fn now() -> Result<Duration, Refusal> {
    System::of().since_epoch().map_err(|unread| refused(&unread))
}

/// The front's time in microseconds, as the engine holds times.
///
/// # Errors
/// `ClockBeforeEpoch` for a clock before 1970; `ClockBeyondRange` for one past an i64 of microseconds.
pub(crate) fn now_micros() -> Result<i64, Refusal> {
    System::of().micros().map_err(|unread| refused(&unread))
}
