//! A transaction's header as a row of the transactions table.


crate::schema!(Transactions = 19 => "transactions" => "The transactions table."; step Transactions = 6, Record, Compatible, "transactions", || Statement::Create(Box::new(tagged(<Header<crate::cause::Cause, base::mark::Lent>>::table()))));

use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored};
use crate::transaction::names::{Column, Constraint};
use crate::trigger::Column as TriggerColumn;
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use record::start::Under;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};
use transaction::outcome::Cause;
use transaction::refusal::Refusal;
use transaction::{Body, Header};

impl<C: Cause, M> crate::stored::Reaches for Header<C, M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::Transactions, Column::Wall, Column::Id, crate::stored::Cover::Nothing, crate::stored::Keep::Cells);
}

impl<C: Cause, M> Stored for Header<C, M> {
    type Mark = M;
    type Column = Column;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(Column::Table);
        let _columns = table
            .col(Kind::Id.column(Column::Wall))
            .col(Kind::Id.column(Column::Id))
            .col(Kind::Id.column(Column::Trigger))
            .col(Kind::Text.column(Column::Reason))
            .col(Kind::Time.column(Column::Time))
            .col(Kind::Text.column(Column::Kind))
            .col(Kind::Int.column(Column::KindVersion));
        for (column, kind) in Column::outcome() {
            let _outcome = table.col(kind.absent_column(column));
        }
        let _leaf = table.col(Kind::Leaf.column(Column::Leaf));
        let _key = table.primary_key(Index::create().name(Iden::to_string(&Constraint::Key)).col(Column::Wall).col(Column::Id));
        let _reference = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&Constraint::Trigger))
                .from(Column::Table, (Column::Wall, Column::Trigger))
                .to(TriggerColumn::Table, (TriggerColumn::Wall, TriggerColumn::Id)),
        );
        let _with_path = table.check(Column::outcome_check());
        table.to_owned()
    }

    fn columns() -> Vec<Column> {
        vec![
            Column::Wall,
            Column::Id,
            Column::Trigger,
            Column::Reason,
            Column::Time,
            Column::Kind,
            Column::KindVersion,
            Column::Refusal,
            Column::RefusalPath,
            Column::Leaf,
        ]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let mut cells = vec![
            Cell::Id(self.wall()),
            Cell::Id(self.id()),
            Cell::Id(self.trigger()),
            Cell::Text(self.reason().to_owned()),
            Cell::Time(self.time()),
            Cell::Text(self.under().name().to_owned()),
            Cell::Int(self.under().version()),
        ];
        cells.extend(Column::outcome_cells(self.outcome())?);
        cells.push(Cell::Leaf(self.leaf()));
        Ok(cells)
    }
}

impl<C: Cause> Lends for Header<C> {}

impl<C: Cause> Reads for Header<C, Read> {
    fn read(cells: &dyn Cells<Column>) -> Result<Self, Refusal> {
        let body = Body::<C>::stored(
            cells.id(&Column::Wall)?,
            cells.id(&Column::Id)?,
            cells.id(&Column::Trigger)?,
            cells.text(&Column::Reason)?,
            cells.time(&Column::Time)?,
            Under::of(cells.text(&Column::Kind)?, cells.int(&Column::KindVersion)?)?,
            Column::outcome_of(cells)?,
        )?;
        Ok(Self::stored(body, cells.leaf(&Column::Leaf)?))
    }
}
