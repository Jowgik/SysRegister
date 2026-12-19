//! The keys a kept row defines, read from its cells.

use super::defines::Defines;
use super::putting::Hung;
use super::reached::Reached;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use seal::table::Table as SealTable;
use store::stored::{Cell, Reads, Row as StoredRow, Stored};
use transaction::Header;

impl Hung {
    /// The keys a kept row (`Keep::Cells`) defines for the commit's reach, with what each is a key of: the row read from `cells` by
    /// its type's own parser, its keys as that type defines them (`Defines`, the one statement `Reach::of` reads too). These are the keys the seal asks the sheet's groups for (`Sheet::seed`).
    ///
    /// # Errors
    /// `StatementMismatch` for a table whose cells the writer does not keep; the unit's refusal of the cells.
    pub(crate) fn defined(&self, cells: &[Cell]) -> Result<Vec<(Reached, Uuid)>, Refusal> {
        match self.table {
            SealTable::Transactions => Ok(Header::<crate::cause::Cause, Read>::read(&StoredRow::of(Header::<crate::cause::Cause, Read>::columns(), cells))?.defines()),
            SealTable::Actions => Ok(action::Row::<Read>::read(&StoredRow::of(action::Row::<Read>::columns(), cells))?.defines()),
            SealTable::NodeVersions => Ok(node::VersionRow::<Read>::read(&StoredRow::of(node::VersionRow::<Read>::columns(), cells))?.defines()),
            SealTable::ActNodes
            | SealTable::ActionFacts
            | SealTable::Attempts
            | SealTable::Commands
            | SealTable::FactDeclarationEnds
            | SealTable::FactDeclarations
            | SealTable::Facts
            | SealTable::GrantNodes
            | SealTable::Holdings
            | SealTable::MeasureEnds
            | SealTable::Measures
            | SealTable::Memberships
            | SealTable::NodeCurrent
            | SealTable::NodeFacts
            | SealTable::Nodes
            | SealTable::OriginKeyEnds
            | SealTable::OriginKeys
            | SealTable::Paths
            | SealTable::Repeats
            | SealTable::TransactionFacts
            | SealTable::TriggerFacts
            | SealTable::Triggers
            | SealTable::UnitVersions
            | SealTable::Units
            | SealTable::WallRootNodes => Err(UnitRefusal::StatementMismatch.into()),
        }
    }
}
