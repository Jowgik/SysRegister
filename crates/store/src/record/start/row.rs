//! A unit's start as a row of the units table.


crate::schema!(Units = 23 => "units" => "The units table: the unit each start makes."; step Units = 1, Record, Compatible, "units", || Statement::Create(Box::new(tagged(<Start>::table()))));

use crate::record::start::names::StartColumn;
use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored};
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use record::refusal::Refusal;
use record::start::{Modded, Modding, Start, Under};
use record::value::{Permit, Sides};
use sea_query::{Iden, Index, Table, TableCreateStatement};

impl<M> crate::stored::Reaches for Start<M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::Units, StartColumn::Wall, StartColumn::Tx, crate::stored::Cover::Leaf, crate::stored::Keep::Nothing);
}

impl<M> Stored for Start<M> {
    type Mark = M;
    type Column = StartColumn;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        Table::create()
            .table(StartColumn::Table)
            .col(Kind::Id.column(StartColumn::Wall))
            .col(Kind::Id.column(StartColumn::Unit))
            .col(Kind::Id.column(StartColumn::Tx))
            .col(Kind::Int.column(StartColumn::Owe))
            .col(Kind::Int.column(StartColumn::Hold))
            .col(Kind::Text.column(StartColumn::Kind))
            .col(Kind::Int.column(StartColumn::KindVersion))
            .col(Kind::Int.absent_column(StartColumn::ModClass))
            .col(Kind::Bytes.absent_column(StartColumn::ModBody))
            .primary_key(Index::create().name(StartColumn::Key.unquoted()).col(StartColumn::Wall).col(StartColumn::Unit))
            .to_owned()
    }

    fn columns() -> Vec<StartColumn> {
        vec![StartColumn::Wall, StartColumn::Unit, StartColumn::Tx, StartColumn::Owe, StartColumn::Hold, StartColumn::Kind, StartColumn::KindVersion, StartColumn::ModClass, StartColumn::ModBody]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let (class, body) = match self.under().modding() {
            Modding::Modded(modded) => (Cell::Int(modded.class()), Cell::Bytes(modded.body().to_owned())),
            Modding::Unmodded => (Cell::Absent(Kind::Int), Cell::Absent(Kind::Bytes)),
        };
        Ok(vec![
            Cell::Id(self.wall()),
            Cell::Id(self.unit()),
            Cell::Id(self.tx()),
            Cell::Int(self.sides().owe().number()),
            Cell::Int(self.sides().hold().number()),
            Cell::Text(self.under().name().to_owned()),
            Cell::Int(self.under().version()),
            class,
            body,
        ])
    }
}

impl Lends for Start {}

impl Reads for Start<Read> {
    fn read(cells: &dyn Cells<StartColumn>) -> Result<Self, Refusal> {
        let (wall, unit, tx) = (cells.id(&StartColumn::Wall)?, cells.id(&StartColumn::Unit)?, cells.id(&StartColumn::Tx)?);
        let sides = Sides::declare(Permit::from_number(cells.int(&StartColumn::Owe)?)?, Permit::from_number(cells.int(&StartColumn::Hold)?)?);
        let (name, version) = (cells.text(&StartColumn::Kind)?, cells.int(&StartColumn::KindVersion)?);
        let read = (cells.int_or_absent(&StartColumn::ModClass)?, cells.bytes_or_absent(&StartColumn::ModBody)?);
        let under = match read {
            (None, None) => Under::of(name, version)?,
            (Some(class), Some(body)) => Under::modded(name, version, Modded::of(class, body)?)?,
            // A mod is its class and its body together: a row that holds one without the other holds no mod the engine wrote.
            (Some(_), None) | (None, Some(_)) => return Err(Refusal::ModHalfStored),
        };
        Ok(Self::stored(wall, unit, tx, sides, under))
    }
}
