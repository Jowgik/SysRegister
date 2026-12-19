//! The time a claim was made, read from its id.

use contract::refusal::Refusal;
use trigger::claim::Claim;

/// The time a claim was made, in microseconds, read from its id (a version 7 id): the one reading of it, for the claim's window
/// and a second factor's alike.
pub(crate) trait Made {
    /// The time in microseconds.
    ///
    /// # Errors
    /// The abstract unit's `ClockBeyondRange` for one past an i64 of microseconds (`base::id::micros`, the one reading of an id's
    /// time; a claim's id is a version 7 id, held to that when it was read).
    fn made(&self) -> Result<i64, Refusal>;
}

impl Made for Claim {
    fn made(&self) -> Result<i64, Refusal> {
        Ok(base::id::micros(self.id())?)
    }
}
