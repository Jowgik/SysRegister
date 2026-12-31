//! An origin's key as a row of the key table.

crate::schema!(OriginKeys = 16 => "origin_keys" => "The origin keys table: the public keys an act began."; step OriginKeys = 33, Record, Compatible, "origin keys", || Statement::Create(Box::new(tagged(<KeyRow>::table()))));

use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored};
use crate::trigger::key::names::{KeyColumn, KeyConstraint};
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Iden, Index, Table, TableCreateStatement};
use trigger::key::{KeyNamed, KeyRow, PublicKey};
use trigger::refusal::Refusal;

impl<M> crate::stored::Reaches for KeyRow<M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::OriginKeys, KeyColumn::Wall, KeyColumn::Tx, crate::stored::Cover::Leaf, crate::stored::Keep::Nothing);
}

impl<M> Stored for KeyRow<M> {
    type Mark = M;
    type Column = KeyColumn;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(KeyColumn::Table);
        let _columns = table
            .col(Kind::Id.column(KeyColumn::Wall))
            .col(Kind::Id.column(KeyColumn::Origin))
            .col(Kind::Id.column(KeyColumn::Id))
            .col(Kind::Id.column(KeyColumn::Agent))
            .col(Kind::Bytes.column(KeyColumn::Public))
            .col(Kind::Time.column(KeyColumn::Start))
            .col(Kind::Id.column(KeyColumn::Tx));
        let _key = table.primary_key(Index::create().name(Iden::to_string(&KeyConstraint::Key)).col(KeyColumn::Wall).col(KeyColumn::Id));
        table
    }

    fn columns() -> Vec<KeyColumn> {
        vec![
            KeyColumn::Wall,
            KeyColumn::Origin,
            KeyColumn::Id,
            KeyColumn::Agent,
            KeyColumn::Public,
            KeyColumn::Start,
            KeyColumn::Tx,
        ]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let public = self.public();
        Ok(vec![
            Cell::Id(self.wall()),
            Cell::Id(public.origin()),
            Cell::Id(public.id()),
            Cell::Id(public.agent()),
            Cell::Bytes(public.bytes().to_vec()),
            Cell::Time(self.start()),
            Cell::Id(self.tx()),
        ])
    }
}

impl Lends for KeyRow {}

impl Reads for KeyRow<Read> {
    fn read(cells: &dyn Cells<KeyColumn>) -> Result<Self, Refusal> {
        let wall = cells.id(&KeyColumn::Wall)?;
        let (origin, id, agent) = (cells.id(&KeyColumn::Origin)?, cells.id(&KeyColumn::Id)?, cells.id(&KeyColumn::Agent)?);
        let public = PublicKey::parse(
            |named| match named {
                KeyNamed::Origin => origin,
                KeyNamed::Id => id,
                KeyNamed::Agent => agent,
            },
            cells.bytes(&KeyColumn::Public)?,
        )?;
        let start = cells.time(&KeyColumn::Start)?;
        let tx = cells.id(&KeyColumn::Tx)?;
        Self::stored(wall, tx, public, start)
    }
}
