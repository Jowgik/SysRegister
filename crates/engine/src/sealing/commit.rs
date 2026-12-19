//! What one committed command hands the seal to put in its block: the act or the repeat it made, with the leaves its rows wrote.

use super::sealed::Sealed;
use crate::refusal::Refusal;
use base::id::Uuid;
use seal::leaves::Leaves;
use seal::refusal::Refusal as SealRefusal;
use seal::table::Table as SealTable;
use seal::written::Written;

/// What one committed command hands the seal: the act or the repeat it made and the leaves its rows wrote, per table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub(super) sealed: Sealed,
    pub(super) written: Written,
}

impl Commit {
    /// The commit of `transaction`: its trigger's leaf, its own leaf and the leaf of each version it made. A commit always
    /// wrote a trigger and a transaction, so it always has a table; a table of versions is absent when it made none.
    ///
    /// # Errors
    /// The seal's refusal of the leaves.
    pub fn of<M>(transaction: Uuid, trigger: [u8; 32], header: [u8; 32], versions: &[record::state::VersionRow<M>]) -> Result<Self, SealRefusal> {
        let written = Written::of(SealTable::Triggers, Leaves::of(trigger, Vec::new()))
            .and(SealTable::Transactions, Leaves::of(header, Vec::new()))?
            .listed(SealTable::UnitVersions, versions.iter().map(record::state::VersionRow::leaf).collect())?;
        Ok(Self { sealed: Sealed::Act(transaction), written })
    }

    /// The commit of a repeated refusal: its one row.
    ///
    /// # Errors
    /// The seal's refusal of the row's leaf.
    pub fn repeat(row: &crate::repeat::RepeatRow) -> Result<Self, Refusal> {
        Ok(Self { sealed: Sealed::Repeat(row.trigger()), written: Written::of(SealTable::Repeats, Leaves::of(row.leaf()?, Vec::new())) })
    }

    /// The same commit, with the leaves it wrote in one more table: the act's node, its action or its memberships. A table
    /// with no leaf is absent.
    ///
    /// # Errors
    /// The seal's refusal of a table named twice.
    pub fn and(self, table: SealTable, leaves: Vec<[u8; 32]>) -> Result<Self, SealRefusal> {
        Ok(Self { sealed: self.sealed, written: self.written.listed(table, leaves)? })
    }

    /// What the commit seals.
    #[must_use]
    pub fn sealed(&self) -> Sealed {
        self.sealed.clone()
    }

    /// The leaves the commit wrote.
    #[must_use]
    pub const fn written(&self) -> &Written {
        &self.written
    }
}
