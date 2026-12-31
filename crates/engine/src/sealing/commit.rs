//! What one committed command hands the seal to put in its block: the act or the repeat it made, with the leaves its rows wrote.

use super::sealed::Sealed;
use crate::refusal::Refusal;
use base::id::Uuid;
use seal::leaves::{Leaves, Listed};
use seal::refusal::Refusal as SealRefusal;
use seal::table::Table as SealTable;
use seal::written::Written;

/// What one committed command hands the seal: the act or the repeat it made and the leaves its rows wrote, per table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub(super) sealed: Sealed,
    pub(super) written: Written,
    /// The leaves of the units a refusal names, sealed in the wall's log of them and never in the block (`Sheet::seal_units`).
    pub(super) units: Listed,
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
        Ok(Self { sealed: Sealed::Act(transaction), written, units: Listed::Empty })
    }

    /// The commit of a repeated refusal: its one row.
    ///
    /// # Errors
    /// The seal's refusal of the row's leaf.
    pub fn repeat(row: &crate::repeat::RepeatRow) -> Result<Self, Refusal> {
        Ok(Self { sealed: Sealed::Repeat(row.trigger()), written: Written::of(SealTable::Repeats, Leaves::of(row.leaf()?, Vec::new())), units: Listed::Empty })
    }

    /// The same commit, of a refusal that names the units whose rows' leaves are `units`, in the order of their lines.
    #[must_use]
    pub(crate) fn naming(self, units: Vec<[u8; 32]>) -> Self {
        Self { units: Leaves::listed(units), ..self }
    }

    /// The same commit, with the leaves it wrote in one more table: the act's node, its action or its memberships. A table
    /// with no leaf is absent.
    ///
    /// # Errors
    /// The seal's refusal of a table named twice.
    pub fn and(self, table: SealTable, leaves: Vec<[u8; 32]>) -> Result<Self, SealRefusal> {
        Ok(Self { sealed: self.sealed, written: self.written.listed(table, leaves)?, units: self.units })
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
