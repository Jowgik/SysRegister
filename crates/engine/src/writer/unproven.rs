//! Counts an attempt whose trigger is not proven.

use super::applying::Applying;
use super::precheck::Precheck;
use super::written::Written;
use crate::command::Sent;
use crate::declaration::fact::CheckedFacts;
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::sheet::Sheet;
use base::time::Stamp;
use trigger::refusal::Refusal as TriggerRefusal;

impl Applying {
    /// A written command whose body does not translate: the trigger is proven first, as for any attempt, so a body nobody signed is
    /// counted as an unproven attempt (the hash it signed is not this body's, or its signature fails) and tells the sender nothing
    /// of how it was read; a body its key signed is refused with the parse's own refusal, and nothing is written.
    ///
    /// # Errors
    /// `refusal`, the parse's, for a body whose trigger is proven; the clock's.
    pub(super) fn untranslated(&mut self, sheet: &mut Sheet, arrived: &Sent, checked: &Precheck, refusal: Refusal) -> Result<Outcome, Refusal> {
        let stamp = self.ticker.next(sheet.reading(), self.last.clone())?;
        let time = match stamp {
            Stamp::Taken(time) | Stamp::WentBack(time) => time,
        };
        let proof = match checked {
            Precheck::Checked(checked) => checked.verify(&self.origin, time, CheckedFacts::None.into()),
            Precheck::Whole => arrived.signed().and_then(|received| received.verify(&self.origin, time, CheckedFacts::None.into())),
            Precheck::Refused(unproven) => Err(unproven.clone()),
        };
        let proven = match proof {
            Ok(proven) => proven,
            Err(unproven) => return self.unprovenly(unproven, time),
        };
        match arrived.presented_hash() {
            Ok(signed_over) if signed_over == proven.payload() => Err(refusal),
            Ok(_other) => self.unprovenly(TriggerRefusal::CommandHashMismatch, time),
            Err(unmade) => self.unprovenly(unmade.into(), time),
        }
    }

    /// An attempt whose trigger is not proven, as the outcome it is (`unproven`).
    fn unprovenly(&mut self, refusal: TriggerRefusal, time: i64) -> Result<Outcome, Refusal> {
        self.attempts.count(refusal.clone(), time)?;
        Ok(Outcome::Unproven(refusal))
    }

    /// An attempt whose trigger is not proven: it writes nothing and is counted by its refusal at `time` (Decided 2026-11-15c).
    pub(super) fn unproven(&mut self, refusal: trigger::refusal::Refusal, time: i64) -> Result<Written, Refusal> {
        self.attempts.count(refusal.clone(), time)?;
        Ok(Written::Nothing(Outcome::Unproven(refusal)))
    }
}
