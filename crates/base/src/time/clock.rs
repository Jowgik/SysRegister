//! The clock a host's time is read from: what a clock answers, and the machine's own.

use super::MICROS_PER_SECOND;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Why a clock's time is no time a host holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unread {
    /// The clock reads before 1970-01-01, by this long.
    BeforeEpoch(Duration),
    /// The time does not fit an i64 of microseconds.
    BeyondRange,
}

/// A clock, passed to what reads the time, so what reads it never names the machine's own.
pub trait Clock: std::fmt::Debug + Send + Sync {
    /// The time now, as the clock shows it.
    fn now(&self) -> SystemTime;

    /// The instant now, which never goes back: what a wait or a duration is measured from.
    fn instant(&self) -> Instant;

    /// The time since 1970-01-01T00:00:00Z.
    ///
    /// # Errors
    /// `BeforeEpoch` for a clock before 1970.
    fn since_epoch(&self) -> Result<Duration, Unread> {
        self.now().duration_since(UNIX_EPOCH).map_err(|before| Unread::BeforeEpoch(before.duration()))
    }

    /// The time in microseconds since 1970-01-01T00:00:00Z, as the engine holds times.
    ///
    /// # Errors
    /// As `since_epoch`; `BeyondRange` past an i64 of microseconds.
    fn micros(&self) -> Result<i64, Unread> {
        i64::try_from(self.since_epoch()?.as_micros()).map_err(|_too_late| Unread::BeyondRange)
    }

    /// The time in whole seconds since 1970-01-01T00:00:00Z.
    ///
    /// # Errors
    /// As `micros`.
    fn seconds(&self) -> Result<i64, Unread> {
        self.micros()?.checked_div(MICROS_PER_SECOND).ok_or(Unread::BeyondRange)
    }
}

/// The machine's clock: the one place the workspace reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum System {
    /// The one machine clock.
    Machine,
}

impl System {
    /// The machine's own clock.
    #[must_use]
    pub const fn of() -> Self {
        Self::Machine
    }
}

impl Clock for System {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }

    fn instant(&self) -> Instant {
        Instant::now()
    }
}
