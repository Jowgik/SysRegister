//! The end of an origin's key as a row of the key end table.

crate::schema!(OriginKeyEnds = 15 => "origin_key_ends" => "The origin key ends table: the keys an act ended."; step OriginKeyEnds = 34, Record, Compatible, "origin key ends", || Statement::Create(Box::new(tagged(<KeyEndRow>::table()))));

use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored};
use crate::trigger::key::end_names::{EndColumn, EndConstraint};
use crate::trigger::key::names::KeyColumn;
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};
use trigger::key::KeyEndRow;
use trigger::refusal::Refusal;

impl<M> crate::stored::Reaches for KeyEndRow<M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::OriginKeyEnds, EndColumn::Wall, EndColumn::Tx, crate::stored::Cover::Leaf, crate::stored::Keep::Nothing);
}

impl<M> Stored for KeyEndRow<M> {
    type Mark = M;
    type Column = EndColumn;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(EndColumn::Table);
        let _columns =
            table
            .col(Kind::Id.column(EndColumn::Wall))
            .col(Kind::Id.column(EndColumn::Key))
            .col(Kind::Time.column(EndColumn::At))
            .col(Kind::Id.column(EndColumn::Tx));
        let _key = table.primary_key(Index::create().name(Iden::to_string(&EndConstraint::Key)).col(EndColumn::Wall).col(EndColumn::Key));
        let _names = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&EndConstraint::Names))
                .from(EndColumn::Table, (EndColumn::Wall, EndColumn::Key))
                .to(KeyColumn::Table, (KeyColumn::Wall, KeyColumn::Id)),
        );
        table.to_owned()
    }

    fn columns() -> Vec<EndColumn> {
        vec![EndColumn::Wall, EndColumn::Key, EndColumn::At, EndColumn::Tx]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![Cell::Id(self.wall()), Cell::Id(self.key()), Cell::Time(self.at()), Cell::Id(self.tx())])
    }
}

impl Lends for KeyEndRow {}

impl Reads for KeyEndRow<Read> {
    fn read(cells: &dyn Cells<EndColumn>) -> Result<Self, Refusal> {
        let (wall, key, at) = (cells.id(&EndColumn::Wall)?, cells.id(&EndColumn::Key)?, cells.time(&EndColumn::At)?);
        Self::stored(wall, cells.id(&EndColumn::Tx)?, key, at)
    }
}
