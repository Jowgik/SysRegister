//! The outcome a stored act records.

use crate::outcome::Outcome;
use crate::recorded::act::Act;
use crate::recorded::entry::Entry;

impl Act {
    /// The outcome the act's transaction records, the units a refusal names among it, or the repeat's, as a replayed clock takes it.
    #[must_use]
    pub fn outcome(&self) -> Outcome {
        match &self.entry {
            Entry::Act(header, _kept) => Outcome::recorded(header, &self.versions, &self.units),
            Entry::Repeat(row, cause, history) => Outcome::repeated(row, cause.clone(), history.clone()),
        }
    }
}
