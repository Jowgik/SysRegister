//! How a measure's row is written and read back.

use crate::declaration::end::Declared;
use crate::declaration::measure::MeasureRow;
use crate::declaration::refusal::Refusal;
use base::refusal::Refusal as UnitRefusal;
use sea_query::TableCreateStatement;
use store::declaration::measure::MeasureColumn;
use store::stored::{Cell, Cells, Lends, Reads, Stored};
use base::mark::Read;

impl<M> ::store::stored::Reaches for MeasureRow<M> {
    const REACH: ::store::stored::Reach<Self::Column> =
        ::store::stored::Reach::of(::store::table::Table::Measures, MeasureColumn::Wall, MeasureColumn::Tx, ::store::stored::Cover::Leaf, ::store::stored::Keep::Nothing);
}

impl<M> Stored for MeasureRow<M> {
    type Mark = M;
    type Column = MeasureColumn;
    const SEALING: ::store::stored::Sealing<Self::Column> = ::store::stored::Sealing::Reached(<Self as ::store::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        MeasureColumn::create()
    }

    fn columns() -> Vec<MeasureColumn> {
        MeasureColumn::row().collect()
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![
            Cell::Id(Declared::wall(self)),
            Cell::Id(Declared::tx(self)),
            Cell::Int(Declared::line(self)),
            Cell::Id(self.measure()),
        ])
    }
}

impl Lends for MeasureRow {}

impl Reads for MeasureRow<Read> {
    fn read(cells: &dyn Cells<MeasureColumn>) -> Result<Self, Refusal> {
        Self::stored(
            cells.id(&MeasureColumn::Wall)?,
            cells.id(&MeasureColumn::Tx)?,
            cells.int(&MeasureColumn::Line)?,
            cells.id(&MeasureColumn::Measure)?,
        )
    }
}
