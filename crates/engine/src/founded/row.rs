//! One founded wall, as the store holds it.

use crate::founded::names::FoundedColumn;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Lent;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Index, Table, TableCreateStatement};
use store::stored::{Cell, Kind, Lends, Stored};

/// One wall this record founded, with the transaction of its founding act, which the row is derived from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundedRow {
    wall: Uuid,
    transaction: Uuid,
}

impl FoundedRow {
    /// The row of `wall`, founded by `transaction`: made by its founding, and by its reopening when the record holds its founding act and
    /// no row of it.
    pub(crate) const fn of(wall: Uuid, transaction: Uuid) -> Self {
        Self { wall, transaction }
    }
}

impl Stored for FoundedRow {
    type Mark = Lent;
    type Column = FoundedColumn;
    const SEALING: ::store::stored::Sealing<Self::Column> = ::store::stored::Sealing::Outside;
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(FoundedColumn::Table);
        let _columns = table
            .col(Kind::Id.column(FoundedColumn::Wall))
            .col(Kind::Id.column(FoundedColumn::Transaction))
            .primary_key(Index::create().col(FoundedColumn::Wall));
        table.to_owned()
    }

    fn columns() -> Vec<FoundedColumn> {
        vec![FoundedColumn::Wall, FoundedColumn::Transaction]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![Cell::Id(self.wall), Cell::Id(self.transaction)])
    }
}

impl Lends for FoundedRow {}
