//! The outcome a stored act records.

use crate::outcome::Outcome;
use crate::recorded::act::Act;
use crate::recorded::entry::Entry;

impl Act {
    /// The outcome the act's transaction records, or the repeat's, as a replayed clock takes it.
    pub(super) fn outcome(&self) -> Outcome {
        match &self.entry {
            Entry::Act(header, _kept) => match header.outcome() {
                transaction::outcome::Outcome::<crate::cause::Cause>::Applied => Outcome::applied(header, self.versions.clone()),
                transaction::outcome::Outcome::<crate::cause::Cause>::Refused(cause) => Outcome::refused(header, cause),
            },
            Entry::Repeat(row, cause) => Outcome::repeated(row, cause.clone()),
        }
    }
}
