//! A unit's version as a row of the unit versions table.


crate::schema!(UnitVersions = 22 => "unit_versions" => "The unit versions table."; step Versions = 2, Record, Compatible, "unit versions", || Statement::Create(Box::new(tagged(<VersionRow>::table()))));

use crate::record::start::StartColumn;
use crate::record::state::names::VersionColumn;
use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored, from_first};
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use record::refusal::Refusal;
use record::state::VersionRow;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};

impl<M> crate::stored::Reaches for VersionRow<M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::UnitVersions, VersionColumn::Wall, VersionColumn::Tx, crate::stored::Cover::Nothing, crate::stored::Keep::Nothing);
}

impl<M> Stored for VersionRow<M> {
    type Mark = M;
    type Column = VersionColumn;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        Table::create()
            .table(VersionColumn::Table)
            .col(Kind::Id.column(VersionColumn::Wall))
            .col(Kind::Id.column(VersionColumn::Unit))
            .col(Kind::Int.column(VersionColumn::Version))
            .col(Kind::Id.column(VersionColumn::Tx))
            .col(Kind::Time.column(VersionColumn::Time))
            .col(Kind::Leaf.column(VersionColumn::Leaf))
            .primary_key(
                Index::create()
                    .name(VersionColumn::Key.unquoted())
                    .col(VersionColumn::Wall)
                    .col(VersionColumn::Unit)
                    .col(VersionColumn::Version),
            )
            .foreign_key(
                ForeignKey::create()
                    .name(VersionColumn::UnitKey.unquoted())
                    .from(VersionColumn::Table, (VersionColumn::Wall, VersionColumn::Unit))
                    .to(StartColumn::Table, (StartColumn::Wall, StartColumn::Unit)),
            )
            .check((VersionColumn::VersionFromOne, from_first(VersionColumn::Version, record::version::FIRST)))
            .to_owned()
    }

    fn columns() -> Vec<VersionColumn> {
        vec![
            VersionColumn::Wall,
            VersionColumn::Unit,
            VersionColumn::Version,
            VersionColumn::Tx,
            VersionColumn::Time,
            VersionColumn::Leaf,
        ]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![
            Cell::Id(self.wall()),
            Cell::Id(self.unit()),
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
        Self::stored(
            cells.id(&VersionColumn::Wall)?,
            cells.id(&VersionColumn::Unit)?,
            cells.int(&VersionColumn::Version)?,
            cells.id(&VersionColumn::Tx)?,
            cells.time(&VersionColumn::Time)?,
            cells.leaf(&VersionColumn::Leaf)?,
        )
    }
}
