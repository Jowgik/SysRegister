//! Stages the versions an act made.

use super::batching::Batching;
use super::staged::{Staged, Staging};
use super::whole::Memory;
use crate::refusal::Refusal;

impl Memory {
    /// Stages the versions one act of the batch made: the batch's commit applies them to the wall's root with every other act's
    /// of the batch, a unit's last version standing for it. An act that made no version stages nothing.
    ///
    /// # Errors
    /// `UnitRepeatedInBatch` when the act made two versions of one unit.
    pub fn stage_versions(&mut self, versions: &[record::state::VersionRow]) -> Result<(), Refusal> {
        if let (Some(made), Batching::Of(act)) = (versions.first(), Self::batch_of(versions)?) {
            let by = made.tx();
            self.staged = Staging::Staged(match std::mem::replace(&mut self.staged, Staging::Nothing) {
                Staging::Staged(earlier) => Staged { batch: earlier.batch.then(&act), by },
                Staging::Nothing => Staged { batch: act, by },
            });
        }
        Ok(())
    }
}
