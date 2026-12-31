//! Turns an act's outcome into its transaction or its refusal.

use crate::refusal::repeat::Repeat;
use crate::refusal::{Answered, Refusal};
use base::id::Uuid;
use engine::outcome::Outcome;

impl Answered {
    /// How an act's outcome is answered: whole when it was applied, or under the class of its refusal.
    #[must_use]
    pub fn of_outcome(outcome: &Outcome) -> Self {
        match Refusal::applied(outcome) {
            Ok(_transaction) => Self::Whole,
            Err(refusal) => Self::Refused(refusal.class()),
        }
    }
}

impl Refusal {
    /// The act was applied: its transaction; a refusal of the platform's own act is refused with its engine code, a repeat with
    /// its first transaction, an unproven trigger with the trigger unit's refusal.
    ///
    /// # Errors
    /// `Refused`, `Repeated` or `Trigger` as the outcome holds it.
    pub fn applied(outcome: &Outcome) -> Result<Uuid, Self> {
        match outcome {
            Outcome::Applied(done) => Ok(done.transaction()),
            Outcome::Refused(done) => Err(Self::Refused(done.cause())),
            Outcome::Repeated(done) => Err(Self::Repeated(Repeat::new(done.cause(), done.first()))),
            Outcome::Unproven(refusal) => Err(Self::Trigger(refusal.clone())),
        }
    }
}
