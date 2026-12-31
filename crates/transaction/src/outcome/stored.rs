//! The reading back of a stored outcome.

use super::came_to::Outcome;
use super::cause::Cause;
use crate::refusal::Refusal;
use base::refusal::Refusal as UnitRefusal;

impl<C: Cause> Outcome<C> {
    /// The outcome read back from the stored one, whose refusal is its pass path's bytes and its number: the two are read back
    /// by `Passed::from_stored` and by nothing else, so the table that owns the number is named by the path, never searched.
    ///
    /// # Errors
    /// The abstract unit's `PassageMalformed`, or `CauseNumberUnknown` (JG517) when the number names no refusal of the table the
    /// path names: a stored cause the table cannot make is the transaction's own refusal, never the abstract unit's
    /// `CodeUnknown`.
    pub(crate) fn stored(stored: &Outcome<(&[u8], i64)>) -> Result<Self, Refusal> {
        match stored {
            Outcome::Applied => Ok(Self::Applied),
            Outcome::Refused((passage, number)) => match C::from_stored(passage, *number) {
                Ok(cause) => Ok(Self::Refused(cause)),
                Err(UnitRefusal::CodeUnknown) => Err(Refusal::CauseNumberUnknown),
                Err(passed) => Err(Refusal::from(passed)),
            },
        }
    }
}
