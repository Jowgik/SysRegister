//! What a kind has started, counted.

use crate::timed::fired::Fired;
use crate::timed::held::Timed;
use crate::timed::refusal::Refusal;
use trigger::source::{By, Caused};

impl Timed {
    /// The count after one more start.
    ///
    /// # Errors
    /// `FiringsBeyondCount`.
    pub(super) fn one_more(count: i64) -> Result<i64, Refusal> {
        count.checked_add(1).ok_or(Refusal::FiringsBeyondCount)
    }

    /// These kinds after the act `caused` made was written: the kind has started one more, and a due time started is not due again
    /// for its unit.
    ///
    /// # Errors
    /// `FiringsBeyondCount`.
    pub fn fired(&self, caused: &Caused) -> Result<Self, Refusal> {
        let mut next = self.clone();
        let track = Self::one_more(self.started(caused.kind())?)?;
        match caused.by() {
            By::TimeOn { due, node } => {
                // The later of the due time started and the one before it: a due time fired is never due again.
                let last = match self.fired_on(caused.kind(), node) {
                    Fired::At(was) if was > due => was,
                    Fired::At(_) | Fired::Never => due,
                };
                let _before = next.last_on.insert((caused.kind().to_owned(), node), last);
            }
            By::Time(_due) => {}
            By::Act(_) | By::ActOn { .. } => {}
        }
        let _before = next.tracks.insert(caused.kind().to_owned(), track);
        Ok(next)
    }
}
