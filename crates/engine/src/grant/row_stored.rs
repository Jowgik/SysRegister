//! A grant node's row as the store holds it.

use crate::grant::row::Row;
use crate::grant::scope::Clauses;
use crate::kind_rules::refusal::Rule as KindRule;
use crate::refusal::Refusal;
use action::operation::Operation;
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use sea_query::TableCreateStatement;
use store::grant::Column;
use store::stored::{Cell, Cells, Lends, Reads, Stored};

impl<M> ::store::stored::Reaches for Row<M> {
    const REACH: ::store::stored::Reach<Self::Column> =
        ::store::stored::Reach::of(::store::table::Table::GrantNodes, Column::Wall, Column::Node, ::store::stored::Cover::Leaf, ::store::stored::Keep::Nothing);
}

impl<M> Stored for Row<M> {
    type Mark = M;
    type Column = Column;
    const SEALING: ::store::stored::Sealing<Self::Column> = ::store::stored::Sealing::Reached(<Self as ::store::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        store::grant::Column::table()
    }

    fn columns() -> Vec<Column> {
        vec![Column::Wall, Column::Node, Column::Operation, Column::Scope]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![Cell::Id(self.wall), Cell::Id(self.node), Cell::Int(self.operation.number()), Cell::Bytes(self.scope.encode())])
    }
}

impl Lends for Row {}

impl Reads for Row<Read> {
    fn read(cells: &dyn Cells<Column>) -> Result<Self, Refusal> {
        let (wall, node, operation) = (cells.id(&Column::Wall)?, cells.id(&Column::Node)?, Operation::from_number(cells.int(&Column::Operation)?)?);
        let scope = Clauses::decode(cells.bytes(&Column::Scope)?).map_err(KindRule::Unit)?;
        Ok(Self::stored(wall, node, operation, scope))
    }
}
