//! The attempts timer: how long the counts of unproven attempts wait for a batch that writes them.

use super::clock::Clock;
use std::time::Duration;
use tokio::time::Instant;

/// How long the counts of unproven attempts wait for a batch that writes an act before the timer writes them (Decided
/// 2026-11-15c: "on a timer of one minute when no batch comes").
const MINUTE: Duration = Duration::from_secs(60);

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
            Clock::System | Clock::Replay(_) => Self::Minute(Instant::now()),
            #[cfg(feature = "hand-clock")]
            Clock::Hand => Self::Hand,
        }
    }

    /// What is left of the running minute: the time until it ends, or that it has ended; a timer struck by hand waits for nothing.
    pub(super) fn left(&self) -> Left {
        match self {
            Self::Minute(began) => match MINUTE.checked_sub(began.elapsed()) {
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
