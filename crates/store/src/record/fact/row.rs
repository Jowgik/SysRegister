//! A fact as a row of the facts table.


crate::schema!(Facts = 25 => "facts" => "The facts table: the facts of each unit."; step Facts = 3, Record, Compatible, "facts", || Statement::Create(Box::new(tagged(<FactRow>::table()))));

use crate::record::fact::names::FactColumn;
use crate::record::start::StartColumn;
use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored, fact_type_known, from_first};
use base::fact::{FactType, FactValue};
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use record::fact::{FactRow, Stance};
use record::refusal::Refusal;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};

impl<M> crate::stored::Reaches for FactRow<M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::UnitVersions, FactColumn::Wall, FactColumn::Tx, crate::stored::Cover::Nothing, crate::stored::Keep::Nothing);
}

impl<M> Stored for FactRow<M> {
    type Mark = M;
    type Column = FactColumn;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        Table::create()
            .table(FactColumn::Table)
            .col(Kind::Id.column(FactColumn::Wall))
            .col(Kind::Id.column(FactColumn::Unit))
            .col(Kind::Id.column(FactColumn::Attribute))
            .col(Kind::Int.column(FactColumn::Tag))
            .col(Kind::Bytes.column(FactColumn::Value))
            .col(Kind::Int.column(FactColumn::Stance))
            .col(Kind::Id.column(FactColumn::Tx))
            .col(Kind::Int.column(FactColumn::Line))
            .primary_key(
                Index::create().name(FactColumn::Key.unquoted()).col(FactColumn::Wall).col(FactColumn::Tx).col(FactColumn::Line),
            )
            .foreign_key(
                ForeignKey::create()
                    .name(FactColumn::UnitKey.unquoted())
                    .from(FactColumn::Table, (FactColumn::Wall, FactColumn::Unit))
                    .to(StartColumn::Table, (StartColumn::Wall, StartColumn::Unit)),
            )
            .check((FactColumn::TagKnown, fact_type_known(FactColumn::Tag)))
            .check((FactColumn::LineFromOne, from_first(FactColumn::Line, record::line::FIRST)))
            .to_owned()
    }

    fn columns() -> Vec<FactColumn> {
        vec![
            FactColumn::Wall,
            FactColumn::Unit,
            FactColumn::Attribute,
            FactColumn::Tag,
            FactColumn::Value,
            FactColumn::Stance,
            FactColumn::Tx,
            FactColumn::Line,
        ]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![
            Cell::Id(self.wall()),
            Cell::Id(self.unit()),
            Cell::Id(self.attribute()),
            Cell::Int(self.value().fact_type().number()),
            Cell::Bytes(self.value().encode()),
            Cell::Int(self.stance().number()),
            Cell::Id(self.tx()),
            Cell::Int(self.line()),
        ])
    }
}

impl Lends for FactRow {}

impl Reads for FactRow<Read> {
    fn read(cells: &dyn Cells<FactColumn>) -> Result<Self, Refusal> {
        let (wall, unit, attribute) = (cells.id(&FactColumn::Wall)?, cells.id(&FactColumn::Unit)?, cells.id(&FactColumn::Attribute)?);
        let fact_type = FactType::from_number(cells.int(&FactColumn::Tag)?)?;
        let value = FactValue::decode(&fact_type, cells.bytes(&FactColumn::Value)?)?;
        let stance = Stance::from_number(cells.int(&FactColumn::Stance)?)?;
        Self::stored(wall, unit, cells.id(&FactColumn::Tx)?, cells.int(&FactColumn::Line)?, attribute, value, stance)
    }
}
