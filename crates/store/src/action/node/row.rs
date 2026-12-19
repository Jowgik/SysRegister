//! An act's node as a row of the act nodes table.


crate::schema!(ActNodes = 1 => "act_nodes" => "The act nodes table: what each act's node records of the act (the operation it called, the level it entered by)."; step ActNodes = 36, Record, Compatible, "act nodes", || Statement::Create(Box::new(tagged(<ActNodeRow<crate::cause::Cause>>::table()))));

use crate::action::node::names::{Column, Constraint};
use crate::grant::Column as GrantColumn;
use crate::node::Column as NodeColumn;
use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored};
use crate::transaction::Column as TransactionColumn;
use action::node::{Row, Used};
use action::operation::{Called, Level, Operation};
use action::refusal::Refusal;
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};
use transaction::outcome::Cause;

impl<C: Cause, M> crate::stored::Reaches for Row<C, M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::ActNodes, Column::Wall, Column::Transaction, crate::stored::Cover::Leaf, crate::stored::Keep::Nothing);
}

impl<C: Cause, M> Stored for Row<C, M> {
    type Mark = M;
    type Column = Column;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(Column::Table);
        let _columns = table
            .col(Kind::Id.column(Column::Wall))
            .col(Kind::Id.column(Column::Node))
            .col(Kind::Id.column(Column::Transaction))
            .col(Kind::Int.absent_column(Column::Operation))
            .col(Kind::Int.column(Column::Level))
            .col(Kind::Id.absent_column(Column::Grant))
            .col(Kind::Int.absent_column(Column::Unheld))
            .col(Kind::Bytes.absent_column(Column::UnheldPath));
        let _key = table.primary_key(Index::create().name(Iden::to_string(&Constraint::Key)).col(Column::Wall).col(Column::Node));
        let _once = table.index(
            Index::create().name(Iden::to_string(&Constraint::OncePerTransaction)).unique().col(Column::Wall).col(Column::Transaction),
        );
        let _node = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&Constraint::Node))
                .from(Column::Table, (Column::Wall, Column::Node))
                .to(NodeColumn::Table, (NodeColumn::Wall, NodeColumn::Id)),
        );
        let _transaction = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&Constraint::Transaction))
                .from(Column::Table, (Column::Wall, Column::Transaction))
                .to(TransactionColumn::Table, (TransactionColumn::Wall, TransactionColumn::Id)),
        );
        let _grant = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&Constraint::Grant))
                .from(Column::Table, (Column::Wall, Column::Grant))
                .to(GrantColumn::Table, (GrantColumn::Wall, GrantColumn::Node)),
        );
        table.to_owned()
    }

    fn columns() -> Vec<Column> {
        vec![Column::Wall, Column::Node, Column::Transaction, Column::Operation, Column::Level, Column::Grant, Column::Unheld, Column::UnheldPath]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let (operation, unheld, path) = match self.called() {
            Called::One(operation) => (Cell::Int(operation.number()), Cell::Absent(Kind::Int), Cell::Absent(Kind::Bytes)),
            Called::NoSingleOne => (Cell::Absent(Kind::Int), Cell::Absent(Kind::Int), Cell::Absent(Kind::Bytes)),
            Called::Unheld(cause) => (Cell::Absent(Kind::Int), Cell::Int(cause.number()), Cell::Bytes(cause.passage_bytes())),
        };
        Ok(vec![
            Cell::Id(self.wall()),
            Cell::Id(self.node()),
            Cell::Id(self.transaction()),
            operation,
            Cell::Int(self.level().number()),
            match self.used() {
                Used::Grant(grant) => Cell::Id(grant),
                Used::Nothing => Cell::Absent(Kind::Id),
            },
            unheld,
            path,
        ])
    }
}

impl<C: Cause> Lends for Row<C> {}

impl<C: Cause> Reads for Row<C, Read> {
    /// The row read in its columns' one order (`columns`), each cell where the row holds it; what the act called is told from
    /// the three columns that hold it, a refused call of a kind read back from its number and pass path by `Passed::from_stored`.
    fn read(cells: &dyn Cells<Column>) -> Result<Self, Refusal> {
        let (wall, node, transaction) = (cells.id(&Column::Wall)?, cells.id(&Column::Node)?, cells.id(&Column::Transaction)?);
        let operation = cells.int_or_absent(&Column::Operation)?;
        let level = Level::from_number(cells.int(&Column::Level)?)?;
        let used = match cells.id_or_absent(&Column::Grant)? {
            Some(grant) => Used::Grant(grant),
            None => Used::Nothing,
        };
        let called = match (operation, cells.int_or_absent(&Column::Unheld)?, cells.bytes_or_absent(&Column::UnheldPath)?) {
            (Some(number), None, None) => Called::One(Operation::from_number(number)?),
            (None, None, None) => Called::NoSingleOne,
            (None, Some(number), Some(path)) => Called::Unheld(C::from_stored(path, number)?),
            (Some(_operation), Some(_unheld), Some(_) | None) => return Err(Refusal::CalledTwoWays),
            (Some(_) | None, None, Some(_)) | (None, Some(_), None) => return Err(Refusal::Unit(UnitRefusal::StoredNull)),
        };
        Ok(Self::stored(wall, node, transaction, called, level, used))
    }
}
