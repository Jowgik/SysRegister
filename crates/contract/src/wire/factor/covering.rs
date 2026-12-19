//! Says whether a second factor covers an act.

use crate::refusal::Refusal;
use crate::wire::factor::Factor;

impl Factor {
    /// The factor covers an act made at `act` (microseconds): passed no later than the act and at most 5 minutes before it.
    ///
    /// # Errors
    /// `TimeBeyondRange` when the act's distance from the factor does not fit a time.
    pub const fn covers(&self, act: i64) -> Result<Covered, Refusal> {
        match act.checked_sub(self.at) {
            Some(since) if self.at <= act && since <= FACTOR_WINDOW => Ok(Covered::Within),
            Some(_since) => Ok(Covered::Outside),
            None => Err(Refusal::TimeBeyondRange),
        }
    }
}

/// Whether a second factor covers an act (`Factor::covers`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Covered {
    /// Passed no later than the act and at most 5 minutes before it.
    Within,
    /// Passed after the act, or longer before it.
    Outside,
}

/// How long a passed second factor covers a live-key act, in microseconds (ADR 0005 section 2: 5 minutes).
const FACTOR_WINDOW: i64 = 300_000_000;
