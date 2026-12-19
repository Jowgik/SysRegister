//! Whether the writer looks at the wall's clock by itself.

use super::applying::Applying;
use super::ticker::Ticker;

/// Whether the writer looks at the wall's clock for due times by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Looking {
    /// It holds a scheduled kind and is on the database's clock.
    ForDue,
    /// It holds no scheduled kind, or replays a record.
    Not,
}

impl Applying {
    /// Whether the writer looks at the wall's clock for due times by itself: it holds a scheduled kind and is on the database's
    /// clock, not a replayed one.
    pub(super) fn looks(&self) -> Looking {
        match (&self.ticker, self.timed.schedules()) {
            (Ticker::System(_), true) => Looking::ForDue,
            (Ticker::System(_), false) | (Ticker::Replay(_), true | false) => Looking::Not,
        }
    }
}
