//! A node's header as a row of the nodes table.

crate::schema!(Nodes = 14 => "nodes" => "The nodes table: the node each act begins, with its facts."; step Nodes = 17, Record, Compatible, "nodes", || Statement::Create(Box::new(tagged(<NodeHeader>::table()))));

use crate::node::constraint::Constraint;
use crate::node::node_names::Column;
use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored};
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use node::Header;
use node::refusal::Refusal;
use record::start::Under;
use sea_query::{Iden, Index, Table, TableCreateStatement};

impl<M> crate::stored::Reaches for Header<M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::Nodes, Column::Wall, Column::Id, crate::stored::Cover::Nothing, crate::stored::Keep::Nothing);
}

impl<M> Stored for Header<M> {
    type Mark = M;
    type Column = Column;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        Table::create()
            .table(Column::Table)
            .col(Kind::Id.column(Column::Wall))
            .col(Kind::Id.column(Column::Id))
            .col(Kind::Text.column(Column::Kind))
            .col(Kind::Int.column(Column::KindVersion))
            .primary_key(Index::create().name(Constraint::Key.unquoted()).col(Column::Wall).col(Column::Id))
            .to_owned()
    }

    fn columns() -> Vec<Column> {
        vec![Column::Wall, Column::Id, Column::Kind, Column::KindVersion]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![Cell::Id(self.wall()), Cell::Id(self.id()), Cell::Text(self.under().name().to_owned()), Cell::Int(self.under().version())])
    }
}

impl Lends for Header {}

impl Reads for Header<Read> {
    fn read(cells: &dyn Cells<Column>) -> Result<Self, Refusal> {
        let (wall, id) = (cells.id(&Column::Wall)?, cells.id(&Column::Id)?);
        Ok(Self::stored(wall, id, Under::of(cells.text(&Column::Kind)?, cells.int(&Column::KindVersion)?)?))
    }
}
