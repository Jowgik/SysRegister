//! Is one JSON line of a segment.

use crate::usage::entry::Entry;
use serde::{Deserialize, Serialize};

/// One JSON line of a segment.
#[derive(Debug, Serialize, Deserialize)]
pub struct Line {
    /// Microseconds since 1970-01-01T00:00:00Z when the event happened.
    pub(super) at_micros: i64,
    /// The event itself.
    pub(super) entry: Entry,
}
