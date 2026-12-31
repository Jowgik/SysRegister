//! A node's fact as a row of the node facts table.

crate::schema!(NodeFacts = 12 => "node_facts" => "The node facts table: the facts each node version states."; step NodeFacts = 25, Record, Compatible, "node facts", || Statement::Create(Box::new(tagged(<NodeFactRow>::table()))));

use crate::node::constraint::Constraint;
use crate::node::fact_names::FactColumn;
use crate::node::version_names::VersionColumn;
use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored};
use base::fact::Fact;
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use node::FactRow;
use node::refusal::Refusal;
use record::fact::Stance;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};

impl<M> crate::stored::Reaches for FactRow<M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::NodeFacts, FactColumn::Wall, FactColumn::Tx, crate::stored::Cover::Leaf, crate::stored::Keep::Nothing);
}

impl<M> Stored for FactRow<M> {
    type Mark = M;
    type Column = FactColumn;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        use FactColumn as C;
        Table::create()
            .table(C::Table)
            .col(Kind::Id.column(C::Wall))
            .col(Kind::Id.column(C::Node))
            .col(Kind::Int.column(C::Version))
            .col(Kind::Id.column(C::Attribute))
            .col(Kind::Int.column(C::FactType))
            .col(Kind::Bytes.column(C::Value))
            .col(Kind::Int.column(C::Stance))
            .col(Kind::Id.column(C::Tx))
            .primary_key(
                Index::create().name(Constraint::FactKey.unquoted()).col(C::Wall).col(C::Node).col(C::Version).col(C::Attribute),
            )
            .foreign_key(
                ForeignKey::create()
                    .name(Constraint::FactVersion.unquoted())
                    .from(C::Table, (C::Wall, C::Node, C::Version))
                    .to(VersionColumn::Table, (VersionColumn::Wall, VersionColumn::Node, VersionColumn::Version)),
            )
            .to_owned()
    }

    fn columns() -> Vec<FactColumn> {
        use FactColumn as C;
        vec![C::Wall, C::Node, C::Version, C::Attribute, C::FactType, C::Value, C::Stance, C::Tx]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![
            Cell::Id(self.wall()),
            Cell::Id(self.node()),
            Cell::Int(self.version()),
            Cell::Id(self.fact().attribute()),
            Cell::Int(self.fact().fact_type().number()),
            Cell::Bytes(self.fact().encode()),
            Cell::Int(self.stance().number()),
            Cell::Id(self.tx()),
        ])
    }
}

impl Lends for FactRow {}

impl Reads for FactRow<Read> {
    fn read(cells: &dyn Cells<FactColumn>) -> Result<Self, Refusal> {
        use FactColumn as C;
        let (wall, node, version, attribute) = (cells.id(&C::Wall)?, cells.id(&C::Node)?, cells.int(&C::Version)?, cells.id(&C::Attribute)?);
        let fact_type = Refusal::fact_tag(cells.int(&C::FactType)?)?;
        let fact = Fact::stored(attribute, &fact_type, cells.bytes(&C::Value)?)?;
        let stance = Stance::from_number(cells.int(&C::Stance)?)?;
        Self::stored(wall, node, version, cells.id(&C::Tx)?, fact, stance)
    }
}
