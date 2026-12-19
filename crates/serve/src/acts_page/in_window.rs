//! Whether an act falls inside a query's window.

use super::query::ActsQuery;
use super::window::SECOND_LAST;
use contract::refusal::Refusal;

impl ActsQuery {
    /// Whether an act at `time` falls inside the query's window.
    pub(super) fn in_window(&self, time: i64) -> Result<bool, Refusal> {
        if let Some(from) = self.from && time < from {
            return Ok(false);
        }
        if let Some(to) = self.to && time > to.checked_add(SECOND_LAST).ok_or(Refusal::TimeBeyondRange)? {
            return Ok(false);
        }
        Ok(true)
    }
}
