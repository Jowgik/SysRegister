//! A node's last version as a row of the node current table.

crate::schema!(NodeCurrent = 11 => "node_current" => "The node current table: the last version of each node."; step NodeCurrent = 26, Record, Compatible, "node current", || Statement::Create(Box::new(tagged(<NodeCurrent>::table()))));

use crate::node::constraint::Constraint;
use crate::node::current_names::CurrentColumn;
use crate::node::version_names::VersionColumn;
use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored};
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use node::Current;
use node::refusal::Refusal;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};

impl<M> crate::stored::Reaches for Current<M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::NodeCurrent, CurrentColumn::Wall, CurrentColumn::Tx, crate::stored::Cover::Leaf, crate::stored::Keep::Nothing);
}

impl<M> Stored for Current<M> {
    type Mark = M;
    type Column = CurrentColumn;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        use CurrentColumn as C;
        Table::create()
            .table(C::Table)
            .col(Kind::Id.column(C::Wall))
            .col(Kind::Id.column(C::Node))
            .col(Kind::Int.column(C::Version))
            .col(Kind::Leaf.column(C::Leaf))
            .col(Kind::Id.column(C::Tx))
            .primary_key(Index::create().name(Constraint::CurrentKey.unquoted()).col(C::Wall).col(C::Node).col(C::Version))
            .foreign_key(
                ForeignKey::create()
                    .name(Constraint::CurrentVersion.unquoted())
                    .from_tbl(C::Table)
                    .from_col(C::Wall)
                    .from_col(C::Node)
                    .from_col(C::Version)
                    .from_col(C::Leaf)
                    .to_tbl(VersionColumn::Table)
                    .to_col(VersionColumn::Wall)
                    .to_col(VersionColumn::Node)
                    .to_col(VersionColumn::Version)
                    .to_col(VersionColumn::Leaf),
            )
            .to_owned()
    }

    fn columns() -> Vec<CurrentColumn> {
        use CurrentColumn as C;
        vec![C::Wall, C::Node, C::Version, C::Leaf, C::Tx]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![Cell::Id(self.wall()), Cell::Id(self.node()), Cell::Int(self.version()), Cell::Leaf(self.leaf()), Cell::Id(self.tx())])
    }
}

impl Lends for Current {}

impl Reads for Current<Read> {
    fn read(cells: &dyn Cells<CurrentColumn>) -> Result<Self, Refusal> {
        use CurrentColumn as C;
        let (wall, node, version, leaf) = (cells.id(&C::Wall)?, cells.id(&C::Node)?, cells.int(&C::Version)?, cells.leaf(&C::Leaf)?);
        Self::stored(wall, node, version, cells.id(&C::Tx)?, leaf)
    }
}
