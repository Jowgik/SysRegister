//! A unit's holding as a row of the holdings table.


crate::schema!(Holdings = 26 => "holdings" => "The holdings table: one unit's net in one measure in one transaction, with the balance after it."; step Holdings = 4, Record, Compatible, "holdings", || Statement::Create(Box::new(tagged(<HoldingRow>::table()))));

use crate::record::start::StartColumn;
use crate::record::value::names::HoldingColumn;
use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored, from_first};
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use record::refusal::Refusal;
use record::value::HoldingRow;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};

impl<M> crate::stored::Reaches for HoldingRow<M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::UnitVersions, HoldingColumn::Wall, HoldingColumn::Tx, crate::stored::Cover::Nothing, crate::stored::Keep::Nothing);
}

impl<M> Stored for HoldingRow<M> {
    type Mark = M;
    type Column = HoldingColumn;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        Table::create()
            .table(HoldingColumn::Table)
            .col(Kind::Id.column(HoldingColumn::Wall))
            .col(Kind::Id.column(HoldingColumn::Unit))
            .col(Kind::Id.column(HoldingColumn::Measure))
            .col(Kind::Int.column(HoldingColumn::Amount))
            .col(Kind::Int.column(HoldingColumn::Balance))
            .col(Kind::Id.column(HoldingColumn::Tx))
            .col(Kind::Int.column(HoldingColumn::Line))
            .primary_key(
                Index::create()
                    .name(HoldingColumn::Key.unquoted())
                    .col(HoldingColumn::Wall)
                    .col(HoldingColumn::Tx)
                    .col(HoldingColumn::Line),
            )
            .foreign_key(
                ForeignKey::create()
                    .name(HoldingColumn::UnitKey.unquoted())
                    .from(HoldingColumn::Table, (HoldingColumn::Wall, HoldingColumn::Unit))
                    .to(StartColumn::Table, (StartColumn::Wall, StartColumn::Unit)),
            )
            .check((HoldingColumn::LineFromOne, from_first(HoldingColumn::Line, record::line::FIRST)))
            .to_owned()
    }

    fn columns() -> Vec<HoldingColumn> {
        vec![
            HoldingColumn::Wall,
            HoldingColumn::Unit,
            HoldingColumn::Measure,
            HoldingColumn::Amount,
            HoldingColumn::Balance,
            HoldingColumn::Tx,
            HoldingColumn::Line,
        ]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![
            Cell::Id(self.wall()),
            Cell::Id(self.unit()),
            Cell::Id(self.measure()),
            Cell::Int(self.amount()),
            Cell::Int(self.balance()),
            Cell::Id(self.tx()),
            Cell::Int(self.line()),
        ])
    }
}

impl Lends for HoldingRow {}

impl Reads for HoldingRow<Read> {
    fn read(cells: &dyn Cells<HoldingColumn>) -> Result<Self, Refusal> {
        let (wall, unit, measure) = (cells.id(&HoldingColumn::Wall)?, cells.id(&HoldingColumn::Unit)?, cells.id(&HoldingColumn::Measure)?);
        let (amount, balance) = (cells.int(&HoldingColumn::Amount)?, cells.int(&HoldingColumn::Balance)?);
        Self::stored(wall, unit, cells.id(&HoldingColumn::Tx)?, cells.int(&HoldingColumn::Line)?, measure, amount, balance)
    }
}
