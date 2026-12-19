//! What the reading task has published.

use crate::refusal::Refusal;

/// What the reading task has published: nothing yet, the first value of its channel, or a reading of the database's time and
/// the last ask it covers.
#[derive(Debug, Clone)]
pub enum Reading {
    /// No reading has been made: it covers no ask, since every ask is at place 1 or later (`Time::ask`).
    Unread,
    /// A reading, and the last ask it covers.
    Read {
        /// The last ask it covers.
        covers: u64,
        /// The database's time, or its refusal.
        time: Result<i64, Refusal>,
    },
}

impl Reading {
    /// Whether this reading covers the ask at `ticket`.
    pub(super) const fn covers(&self, ticket: u64) -> bool {
        match self {
            Self::Unread => false,
            Self::Read { covers, time: _ } => *covers >= ticket,
        }
    }
}
