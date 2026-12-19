//! The interval a key is valid in.

use super::key_end::KeyEnd;
use crate::refusal::Refusal;

/// When a key is valid: from its start, included, until its end, not included, or with no end. Its two fields are one
/// interval made only by `parse`, so an interval whose end is at or before its start is never held (audit P16, brief row
/// A6), and whether a time falls inside it is the interval's own rule (`holds`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Validity {
    start: i64,
    end: KeyEnd,
}

impl Validity {
    /// The interval from `start` to `end`.
    pub(super) fn parse(start: i64, end: KeyEnd) -> Result<Self, Refusal> {
        match end {
            KeyEnd::Ended(at) if at <= start => Err(Refusal::KeyEndsBeforeStart),
            KeyEnd::Ended(_) | KeyEnd::Open => Ok(Self { start, end }),
        }
    }

    /// The time the interval starts.
    #[must_use]
    pub const fn start(&self) -> i64 {
        self.start
    }

    /// The time the interval ends, or that it is open.
    #[must_use]
    pub fn end(&self) -> KeyEnd {
        self.end.clone()
    }

    /// Whether `at` falls inside the interval.
    pub(super) fn holds(&self, at: i64) -> Result<(), Refusal> {
        if at < self.start {
            return Err(Refusal::KeyNotYetValid);
        }
        match self.end {
            KeyEnd::Ended(end) if at >= end => Err(Refusal::KeyEnded),
            KeyEnd::Ended(_) | KeyEnd::Open => Ok(()),
        }
    }
}
