//! Counts an unproven attempt by its refusal.

use crate::attempts::counts::{Attempts, Tally};
use crate::refusal::Refusal;
use trigger::refusal::Refusal as TriggerRefusal;

impl Attempts {
    /// One attempt refused by `refusal` at the writer's time `time`, counted.
    ///
    /// # Errors
    /// `AttemptsBeyondCount` when the refusal's count would pass the largest a row holds.
    pub(crate) fn count(&mut self, refusal: TriggerRefusal, time: i64) -> Result<(), Refusal> {
        let tally = match self.counts.get(&refusal) {
            Some(was) => Tally { count: was.count.checked_add(1).ok_or(Refusal::AttemptsBeyondCount)?, first: was.first.min(time), last: was.last.max(time) },
            None => Tally { count: 1, first: time, last: time },
        };
        let _was = self.counts.insert(refusal, tally);
        Ok(())
    }
}
