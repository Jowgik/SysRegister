//! The attempts timer: how long the counts of unproven attempts wait for a batch that writes them.

use super::clock::Clock;
use base::limits::ATTEMPTS_WRITE_WAIT;
use base::time::Clock as _;
use std::time::{Duration, Instant};

/// The attempts timer as a writer holds it.
#[derive(Debug, Clone)]
pub enum Timer {
    /// Each minute: the instant the running minute began.
    Minute(Instant),
    /// Struck by hand (`Writer::minute`).
    #[cfg(feature = "hand-clock")]
    Hand,
}

impl Timer {
    /// The timer of a writer on `clock`, its first minute beginning now.
    pub(super) fn of(clock: &Clock) -> Self {
        match clock {
            Clock::System | Clock::Replay(_) => Self::minute(),
            #[cfg(feature = "hand-clock")]
            Clock::Hand => Self::Hand,
        }
    }

    /// A minute beginning now.
    pub(super) fn minute() -> Self {
        Self::Minute(base::time::System::of().instant())
    }

    /// What is left of the running minute: the time until it ends, or that it has ended; a timer struck by hand waits for nothing.
    pub(super) fn left(&self) -> Left {
        match self {
            Self::Minute(began) => match ATTEMPTS_WRITE_WAIT.checked_sub(base::time::System::of().instant().duration_since(*began)) {
                Some(rest) if !rest.is_zero() => Left::Running(rest),
                // The minute has run to its end, or past it: the elapsed time is not below the minute.
                Some(_) | None => Left::Ended,
            },
            #[cfg(feature = "hand-clock")]
            Self::Hand => Left::ByHand,
        }
    }
}

/// What is left of a timer's minute (`Timer::left`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Left {
    /// The minute runs, for this long yet.
    Running(Duration),
    /// The minute has ended: the attempts are due.
    Ended,
    /// The timer is struck by hand and waits for nothing.
    #[cfg(feature = "hand-clock")]
    ByHand,
}
