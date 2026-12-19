//! Updates the wall's root.

use super::batching::Batching;
use super::staged::Staging;
use super::whole::Memory;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use record::state::VersionRow;
use seal::wall_root::Applied;

/// What the batch's one update of the wall's root did: changed it, under the transaction of the last act that made a version, or
/// nothing, for a batch that made no version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rooted {
    /// The root changed: the transaction the batch's path is stored under, and the nodes it changed.
    Changed(Uuid, Applied),
    /// No version was made: the root is as it was.
    Unchanged,
}

impl Memory {
    /// Feeds `versions` to the wall's root at once: each unit's hash becomes its version's leaf. The audit uses it for the
    /// leaves of units held out, between batches.
    ///
    /// # Errors
    /// `UnitRepeatedInBatch` when two versions are of one unit; the abstract unit's refusal from the hash.
    pub fn apply_versions(&mut self, versions: &[VersionRow<Read>]) -> Result<(), Refusal> {
        match Self::batch_of(versions)? {
            Batching::Of(batch) => {
                let _applied = self.wall_root.apply(&batch)?;
            }
            Batching::Empty => {}
        }
        Ok(())
    }

    /// The batch's one update of the wall's root: every version its acts staged applied at once. Given back with the nodes it
    /// changed is the transaction they are stored under, the last act's of the batch that made a version; a batch that made no
    /// version changes nothing and gives none.
    ///
    /// # Errors
    /// The abstract unit's refusal from the hash.
    pub fn apply_staged(&mut self) -> Result<Rooted, Refusal> {
        match std::mem::replace(&mut self.staged, Staging::Nothing) {
            Staging::Staged(staged) => Ok(Rooted::Changed(staged.by, self.wall_root.apply(&staged.batch)?)),
            Staging::Nothing => Ok(Rooted::Unchanged),
        }
    }
}
