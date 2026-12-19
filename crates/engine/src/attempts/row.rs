//! One refusal's attempts, as the store holds them.

use crate::attempts::names::AttemptColumn;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::{Lent, Read};
use base::Passed;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Table, TableCreateStatement};
use std::marker::PhantomData;
use store::stored::{Cell, Cells, Kind, Lends, Reads, Stored};
use trigger::refusal::Refusal as TriggerRefusal;

/// One refusal's attempts at one wall since the row before, as the store holds it. Lent only by the writer's counts (`taken`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttemptRow<M = Lent> {
    pub(super) wall: Uuid,
    pub(super) refusal: TriggerRefusal,
    pub(super) count: i64,
    pub(super) first: i64,
    pub(super) last: i64,
    pub(super) mark: PhantomData<M>,
}

impl<M> AttemptRow<M> {
    /// The refusal the attempts were refused with.
    #[must_use]
    pub fn refusal(&self) -> TriggerRefusal {
        self.refusal.clone()
    }

    /// How many attempts it refused since the row before.
    #[must_use]
    pub const fn count(&self) -> i64 {
        self.count
    }

    /// The writer's time of the first of them.
    #[must_use]
    pub const fn first(&self) -> i64 {
        self.first
    }

    /// The writer's time of the last of them.
    #[must_use]
    pub const fn last(&self) -> i64 {
        self.last
    }
}

impl<M> Stored for AttemptRow<M> {
    type Mark = M;
    type Column = AttemptColumn;
    const SEALING: ::store::stored::Sealing<Self::Column> = ::store::stored::Sealing::Outside;
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(AttemptColumn::Table);
        let _columns = table
            .col(Kind::Id.column(AttemptColumn::Wall))
            .col(Kind::Int.column(AttemptColumn::Refusal))
            .col(Kind::Bytes.column(AttemptColumn::RefusalPath))
            .col(Kind::Int.column(AttemptColumn::Count))
            .col(Kind::Time.column(AttemptColumn::First))
            .col(Kind::Time.column(AttemptColumn::Last));
        table.to_owned()
    }

    fn columns() -> Vec<AttemptColumn> {
        vec![AttemptColumn::Wall, AttemptColumn::Refusal, AttemptColumn::RefusalPath, AttemptColumn::Count, AttemptColumn::First, AttemptColumn::Last]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![
            Cell::Id(self.wall),
            Cell::Int(self.refusal.number()),
            Cell::Bytes(self.refusal.passage_bytes()),
            Cell::Int(self.count),
            Cell::Time(self.first),
            Cell::Time(self.last),
        ])
    }
}

impl Lends for AttemptRow {}

impl Reads for AttemptRow<Read> {
    fn read(cells: &dyn Cells<AttemptColumn>) -> Result<Self, Refusal> {
        // Each cell is read in the order `columns` names it: the reader walks the row's cells once, so the number is read
        // before the path beside it, though `from_stored` takes the path first.
        let wall = cells.id(&AttemptColumn::Wall)?;
        let number = cells.int(&AttemptColumn::Refusal)?;
        let path = cells.bytes(&AttemptColumn::RefusalPath)?;
        let count = cells.int(&AttemptColumn::Count)?;
        let first = cells.time(&AttemptColumn::First)?;
        let last = cells.time(&AttemptColumn::Last)?;
        Ok(Self { wall, refusal: TriggerRefusal::from_stored(path, number)?, count, first, last, mark: PhantomData })
    }
}
