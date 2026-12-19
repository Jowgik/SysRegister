//! The check of a stored version against its chain.

use super::before::Before;
use super::changes::Changes;
use super::last::Last;
use super::version::Version;
use super::version_row::VersionRow;
use crate::refusal::Refusal;
use base::mark::Read;

impl VersionRow<Read> {
    /// This stored version held to its chain: made again from `last`, the unit's version before it, itself held to its chain,
    /// and its own stored changes, at its own stored time; the stored row must be the row that makes. The one way a version
    /// read back becomes the last version a new one follows.
    ///
    /// # Errors
    /// `VersionNotOfItsChain` when the stored row is not the one its chain makes; otherwise as `rebuilt`.
    pub fn held<C>(&self, last: &Last, changes: &Changes<C>) -> Result<Version, Refusal> {
        if self.rebuilt(last, changes)? != *self {
            return Err(Refusal::VersionNotOfItsChain);
        }
        Ok(Version { wall: self.wall, unit: self.unit, version: self.version, tx: self.tx, time: self.time, leaf: self.leaf })
    }
}

impl<M> VersionRow<M> {
    /// This stored version made again from the version before it, held to its chain, and its own stored changes, at its own
    /// stored time: what a reader compares the stored row with.
    ///
    /// # Errors
    /// `RowForeign` when the changes are of another wall, unit or transaction than this version; otherwise as `following`.
    pub fn rebuilt<C>(&self, last: &Last, changes: &Changes<C>) -> Result<Self, Refusal> {
        if self.wall != changes.wall || self.unit != changes.unit || self.tx != changes.tx {
            return Err(Refusal::RowForeign);
        }
        last.made_after(changes, self.time)
    }

    /// This stored version made again from what it is made `before` (`Before::First` for a first version, else the stored
    /// version before it) and its own stored changes, at its own stored time: what the seal compares the stored row with, row by
    /// row. The row it gives is no version a new one follows: only `held` makes one.
    ///
    /// # Errors
    /// As `rebuilt`.
    pub fn remade<C>(&self, before: Before<'_, M>, changes: &Changes<C>) -> Result<Self, Refusal> {
        if self.wall != changes.wall || self.unit != changes.unit || self.tx != changes.tx {
            return Err(Refusal::RowForeign);
        }
        Self::made(before, changes, self.time)
    }
}
