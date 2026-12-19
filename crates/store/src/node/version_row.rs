//! A node's version as a row of the node versions table.

crate::schema!(NodeVersions = 13 => "node_versions" => "The node versions table: each version of a node."; step NodeVersions = 24, Record, Compatible, "node versions", || Statement::Create(Box::new(tagged(<NodeVersionRow>::table()))));

use crate::node::constraint::Constraint;
use crate::node::node_names::Column;
use crate::node::version_names::VersionColumn;
use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored, from_first};
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use node::VersionRow;
use node::refusal::Refusal;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};

impl<M> crate::stored::Reaches for VersionRow<M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::NodeVersions, VersionColumn::Wall, VersionColumn::Tx, crate::stored::Cover::Leaf, crate::stored::Keep::Cells);
}

impl<M> Stored for VersionRow<M> {
    type Mark = M;
    type Column = VersionColumn;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        use VersionColumn as C;
        Table::create()
            .table(C::Table)
            .col(Kind::Id.column(C::Wall))
            .col(Kind::Id.column(C::Node))
            .col(Kind::Int.column(C::Version))
            .col(Kind::Id.column(C::Tx))
            .col(Kind::Time.column(C::Time))
            .col(Kind::Leaf.column(C::Leaf))
            .primary_key(Index::create().name(Constraint::VersionKey.unquoted()).col(C::Wall).col(C::Node).col(C::Version))
            .index(
                Index::create().name(Constraint::VersionHead.unquoted()).unique().col(C::Wall).col(C::Node).col(C::Version).col(C::Leaf),
            )
            .foreign_key(
                ForeignKey::create()
                    .name(Constraint::VersionNode.unquoted())
                    .from(C::Table, (C::Wall, C::Node))
                    .to(Column::Table, (Column::Wall, Column::Id)),
            )
            .check((Constraint::VersionFromOne, from_first(C::Version, record::version::FIRST)))
            .to_owned()
    }

    fn columns() -> Vec<VersionColumn> {
        use VersionColumn as C;
        vec![C::Wall, C::Node, C::Version, C::Tx, C::Time, C::Leaf]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![
            Cell::Id(self.wall()),
            Cell::Id(self.node()),
            Cell::Int(self.version()),
            Cell::Id(self.tx()),
            Cell::Time(self.time()),
            Cell::Leaf(self.leaf()),
        ])
    }
}

impl Lends for VersionRow {}

impl Reads for VersionRow<Read> {
    fn read(cells: &dyn Cells<VersionColumn>) -> Result<Self, Refusal> {
        use VersionColumn as C;
        Self::stored(
            cells.id(&C::Wall)?,
            cells.id(&C::Node)?,
            cells.int(&C::Version)?,
            cells.id(&C::Tx)?,
            cells.time(&C::Time)?,
            cells.leaf(&C::Leaf)?,
        )
    }
}
