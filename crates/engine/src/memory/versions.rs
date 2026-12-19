//! The last version of each unit.

use super::whole::Memory;
use base::id::Uuid;
use record::refusal::Refusal as RecordRefusal;
use record::state::Last;

impl Memory {
    /// The last version of `unit`, held to its chain, or `Never` when it has none.
    ///
    /// # Errors
    /// The record unit's refusal of the first stored version of the unit that is not of its chain (`VersionNotOfItsChain`,
    /// `RowForeign`, `VersionWithoutChange`): the unit takes no new version.
    pub fn last_version(&self, unit: Uuid) -> Result<Last, RecordRefusal> {
        match self.versions.get(&unit) {
            Some(Ok(version)) => Ok(Last::Was(version.clone())),
            Some(Err(refusal)) => Err(refusal.clone()),
            None => Ok(Last::Never),
        }
    }
}
