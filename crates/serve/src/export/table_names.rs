//! The naming of a kind's tables.

use super::whole::Export;
use base::refusal::Refusal as UnitRefusal;
use contract::refusal::Refusal;

impl Export {
    /// The name of the current table of the kind at `place`, counted from 0.
    pub(super) fn table(place: usize) -> Result<String, Refusal> {
        let number = place.checked_add(1).ok_or(UnitRefusal::StatementMismatch)?;
        Ok(format!("kind_{number}"))
    }

    /// The name of the history table of the kind at `place`.
    pub(super) fn history(place: usize) -> Result<String, Refusal> {
        Ok(format!("{}_history", Self::table(place)?))
    }
}
