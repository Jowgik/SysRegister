//! Is one JSON line of a segment.

use crate::usage::entry::Entry;
use serde::{Deserialize, Serialize};

/// One JSON line of a segment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Line {
    /// Microseconds since 1970-01-01T00:00:00Z when the event happened.
    pub(super) at_micros: i64,
    /// The event itself.
    pub(super) entry: Entry,
}

impl Line {
    /// One event at `at_micros` (microseconds since 1970-01-01T00:00:00Z).
    #[must_use]
    pub const fn new(at_micros: i64, entry: Entry) -> Self {
        Self { at_micros, entry }
    }

    /// When the event happened, in microseconds since 1970-01-01T00:00:00Z.
    #[must_use]
    pub const fn at_micros(&self) -> i64 {
        self.at_micros
    }

    /// The event itself.
    #[must_use]
    pub const fn entry(&self) -> &Entry {
        &self.entry
    }
}
