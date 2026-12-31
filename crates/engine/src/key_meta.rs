//! The metadata of a named key, kept in its own stored table outside the sealed record: one row per named key, tagged under the
//! wall's key, so the key row keeps its seven original columns and old tag.

use base::id::Uuid;
use base::mark::{Lent, Read};
use sea_query::{Iden, Index, Table, TableCreateStatement};
use std::marker::PhantomData;
use store::stored::{Cell, Cells, Kind, Lends, Reads, Sealing, Stored};
use trigger::key::KeyMeta;

/// The columns of the key metadata table.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum KeyMetaColumn {
    /// The table itself.
    Table,
    /// The wall the key belongs to.
    Wall,
    /// The key's id.
    Key,
    /// The developer who ordered the key.
    OrderedBy,
    /// The key's name.
    Name,
    /// Why the key was made.
    Reason,
    /// What the key's actor is.
    Tag,
    /// What the key's agent may do.
    Role,
}

impl Iden for KeyMetaColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => "origin_key_meta",
            Self::Wall => store::stored::shared::WALL,
            Self::Key => "key_id",
            Self::OrderedBy => "ordered_by",
            Self::Name => "key_name",
            Self::Reason => "key_reason",
            Self::Tag => "key_tag",
            Self::Role => "key_role",
        }
    }
}

/// One named key's metadata row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyMetaRow<M = Lent> {
    wall: Uuid,
    key: Uuid,
    meta: KeyMeta,
    mark: PhantomData<M>,
}

impl KeyMetaRow {
    /// The metadata row of named key `key` in `wall`.
    #[must_use]
    pub const fn new(wall: Uuid, key: Uuid, meta: KeyMeta) -> Self {
        Self { wall, key, meta, mark: PhantomData }
    }
}

impl<M> KeyMetaRow<M> {
    /// The wall the row belongs to.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The key the row describes.
    #[must_use]
    pub const fn key(&self) -> Uuid {
        self.key
    }

    /// The key's metadata.
    #[must_use]
    pub const fn meta(&self) -> &KeyMeta {
        &self.meta
    }

    /// The row as stored: a read row, never lent again.
    #[must_use]
    pub fn kept(&self) -> KeyMetaRow<Read> {
        KeyMetaRow { wall: self.wall, key: self.key, meta: self.meta.clone(), mark: PhantomData }
    }
}

impl<M> Stored for KeyMetaRow<M> {
    type Mark = M;
    type Column = KeyMetaColumn;
    const SEALING: Sealing<Self::Column> = Sealing::Outside;
    type Refusal = trigger::refusal::Refusal;

    fn table() -> TableCreateStatement {
        Table::create()
            .table(KeyMetaColumn::Table)
            .col(Kind::Id.column(KeyMetaColumn::Wall))
            .col(Kind::Id.column(KeyMetaColumn::Key))
            .col(Kind::Id.column(KeyMetaColumn::OrderedBy))
            .col(Kind::Text.column(KeyMetaColumn::Name))
            .col(Kind::Text.column(KeyMetaColumn::Reason))
            .col(Kind::Text.column(KeyMetaColumn::Tag))
            .col(Kind::Text.column(KeyMetaColumn::Role))
            .primary_key(Index::create().name("origin_key_meta_key").col(KeyMetaColumn::Wall).col(KeyMetaColumn::Key))
            .to_owned()
    }

    fn columns() -> Vec<KeyMetaColumn> {
        vec![
            KeyMetaColumn::Wall,
            KeyMetaColumn::Key,
            KeyMetaColumn::OrderedBy,
            KeyMetaColumn::Name,
            KeyMetaColumn::Reason,
            KeyMetaColumn::Tag,
            KeyMetaColumn::Role,
        ]
    }

    fn cells(&self) -> Result<Vec<Cell>, base::refusal::Refusal> {
        let meta = &self.meta;
        Ok(vec![
            Cell::Id(self.wall),
            Cell::Id(self.key),
            Cell::Id(meta.ordered_by()),
            Cell::Text(base::text::column(meta.name())?.to_owned()),
            Cell::Text(base::text::column(meta.reason())?.to_owned()),
            Cell::Text(base::text::column(meta.tag().word())?.to_owned()),
            Cell::Text(base::text::column(meta.role().word())?.to_owned()),
        ])
    }
}

impl Lends for KeyMetaRow {}

impl Reads for KeyMetaRow<Read> {
    fn read(cells: &dyn Cells<KeyMetaColumn>) -> Result<Self, trigger::refusal::Refusal> {
        let wall = cells.id(&KeyMetaColumn::Wall)?;
        let key = cells.id(&KeyMetaColumn::Key)?;
        let ordered = cells.id(&KeyMetaColumn::OrderedBy)?;
        let name = cells.text(&KeyMetaColumn::Name)?;
        let reason = cells.text(&KeyMetaColumn::Reason)?;
        let tag = cells.text(&KeyMetaColumn::Tag)?;
        let role = cells.text(&KeyMetaColumn::Role)?;
        let meta = KeyMeta::restored(ordered, name, reason, tag, role)?;
        Ok(Self { wall, key, meta, mark: PhantomData })
    }
}
