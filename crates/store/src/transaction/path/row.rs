//! A path as a row of the paths table.


crate::schema!(Paths = 27 => "paths" => "The paths table: the amounts each transaction moves from one unit to another."; step Paths = 7, Record, Compatible, "paths", || Statement::Create(Box::new(tagged(<Row>::table()))));

use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored, from_first};
use crate::transaction;
use crate::transaction::path::names::{Column, Constraint};
use ::transaction::path::Row;
use ::transaction::refusal::Refusal;
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};

impl<M> crate::stored::Reaches for Row<'_, M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::Transactions, Column::Wall, Column::Transaction, crate::stored::Cover::Nothing, crate::stored::Keep::Nothing);
}

impl<M> Stored for Row<'_, M> {
    type Mark = M;
    type Column = Column;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(Column::Table);
        let _columns = table
            .col(Kind::Id.column(Column::Wall))
            .col(Kind::Id.column(Column::Transaction))
            .col(Kind::Int.column(Column::Line))
            .col(Kind::Id.column(Column::Measure))
            .col(Kind::Int.column(Column::Amount))
            .col(Kind::Id.column(Column::From))
            .col(Kind::Id.column(Column::To));
        let _key = table.primary_key(
            Index::create().name(Iden::to_string(&Constraint::Key)).col(Column::Wall).col(Column::Transaction).col(Column::Line),
        );
        let _reference = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&Constraint::Transaction))
                .from(Column::Table, (Column::Wall, Column::Transaction))
                .to(transaction::Column::Table, (transaction::Column::Wall, transaction::Column::Id)),
        );
        let _line = table.check((Constraint::LineFromOne, from_first(Column::Line, record::line::FIRST)));
        table.to_owned()
    }

    fn columns() -> Vec<Column> {
        vec![Column::Wall, Column::Transaction, Column::Line, Column::Measure, Column::Amount, Column::From, Column::To]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let path = self.path();
        Ok(vec![
            Cell::Id(self.wall()),
            Cell::Id(self.transaction()),
            Cell::Int(path.line()),
            Cell::Id(path.measure()),
            Cell::Int(path.amount()),
            Cell::Id(path.from()),
            Cell::Id(path.to()),
        ])
    }
}

impl Lends for Row<'_> {}

impl Reads for Row<'_, Read> {
    fn read(cells: &dyn Cells<Column>) -> Result<Self, Refusal> {
        Self::stored(
            cells.id(&Column::Wall)?,
            cells.id(&Column::Transaction)?,
            cells.int(&Column::Line)?,
            cells.id(&Column::Measure)?,
            cells.int(&Column::Amount)?,
            cells.id(&Column::From)?,
            cells.id(&Column::To)?,
        )
    }
}
