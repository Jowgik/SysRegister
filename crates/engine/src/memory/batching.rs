//! Makes one batch of versions for the wall's root.

use super::whole::Memory;
use crate::refusal::Refusal;
use seal::wall_root::{Batch, Changed};

/// Versions as one batch of the wall's root (`Memory::batch_of`): the batch, or no version to make one of.
#[derive(Debug)]
pub enum Batching {
    /// The batch of the versions.
    Of(Batch),
    /// There is no version.
    Empty,
}

impl Memory {
    /// The versions `versions` as one batch of the wall's root, the one way versions reach the tree: each unit's hash is its
    /// version's leaf; `Empty` when there is no version.
    ///
    /// # Errors
    /// `UnitRepeatedInBatch` when two versions are of one unit.
    pub(crate) fn batch_of<'a, M: 'a>(versions: impl IntoIterator<Item = &'a record::state::VersionRow<M>>) -> Result<Batching, Refusal> {
        let mut changed = versions.into_iter().map(|row| Changed::new(row.unit(), row.leaf()));
        let Some(first) = changed.next() else {
            return Ok(Batching::Empty);
        };
        let mut batch = Batch::of(first);
        for next in changed {
            batch = batch.and(next)?;
        }
        Ok(Batching::Of(batch))
    }
}
