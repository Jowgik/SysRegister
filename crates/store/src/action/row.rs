//! An action as a row of the actions table.


crate::schema!(Actions = 3 => "actions" => "The actions table: one action for each act."; step Actions = 19, Record, Compatible, "actions", || Statement::Create(Box::new(tagged(<::action::Row as store::stored::Stored>::table()))));

use crate::action::names::{Column, Constraint};
use crate::node::Column as NodeColumn;
use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored};
use crate::trigger::Column as TriggerColumn;
use action::refusal::Refusal;
use action::{Fields, Row};
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use record::start::Under;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};

impl<M> crate::stored::Reaches for Row<M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::Actions, Column::Wall, Column::Transaction, crate::stored::Cover::Nothing, crate::stored::Keep::Cells);
}

impl<M> Stored for Row<M> {
    type Mark = M;
    type Column = Column;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    /// The actions table as step 19 made it, without its transaction; `add_transaction` adds the column.
    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(Column::Table);
        let _columns = table
            .col(Kind::Id.column(Column::Wall))
            .col(Kind::Id.column(Column::Id))
            .col(Kind::Id.column(Column::Trigger))
            .col(Kind::Id.column(Column::Node))
            .col(Kind::Time.column(Column::Time))
            .col(Kind::Text.column(Column::Kind))
            .col(Kind::Int.column(Column::KindVersion))
            .col(Kind::Leaf.column(Column::Leaf));
        let _key = table.primary_key(Index::create().name(Iden::to_string(&Constraint::Key)).col(Column::Wall).col(Column::Id));
        let _once = table.index(Index::create().name(Iden::to_string(&Constraint::OncePerNode)).unique().col(Column::Wall).col(Column::Node));
        let _trigger = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&Constraint::Trigger))
                .from(Column::Table, (Column::Wall, Column::Trigger))
                .to(TriggerColumn::Table, (TriggerColumn::Wall, TriggerColumn::Id)),
        );
        let _node = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&Constraint::Node))
                .from(Column::Table, (Column::Wall, Column::Node))
                .to(NodeColumn::Table, (NodeColumn::Wall, NodeColumn::Id)),
        );
        table.to_owned()
    }

    fn columns() -> Vec<Column> {
        vec![Column::Wall, Column::Id, Column::Trigger, Column::Node, Column::Time, Column::Transaction, Column::Kind, Column::KindVersion, Column::Leaf]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![
            Cell::Id(self.wall()),
            Cell::Id(self.id()),
            Cell::Id(self.trigger()),
            Cell::Id(self.node()),
            Cell::Time(self.time()),
            Cell::Id(self.transaction()),
            Cell::Text(self.under().name().to_owned()),
            Cell::Int(self.under().version()),
            Cell::Leaf(self.leaf()),
        ])
    }
}

impl Lends for Row {}

impl Reads for Row<Read> {
    fn read(cells: &dyn Cells<Column>) -> Result<Self, Refusal> {
        let own = Fields::new(
            cells.id(&Column::Wall)?,
            cells.id(&Column::Id)?,
            cells.id(&Column::Trigger)?,
            cells.id(&Column::Node)?,
            cells.time(&Column::Time)?,
            cells.id(&Column::Transaction)?,
            Under::of(cells.text(&Column::Kind)?, cells.int(&Column::KindVersion)?)?,
        );
        Self::stored(own, cells.leaf(&Column::Leaf)?)
    }
}
