//! The names the key table is written with.

use crate::stored::shared;
use crate::stored::Kind;
use sea_query::{Iden, Table, TableAlterStatement};

/// The names of the key table's columns: an enum, so no column is named by loose text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum KeyColumn {
    /// The table itself.
    Table,
    /// The wall the key belongs to.
    Wall,
    /// The origin the key proves for.
    Origin,
    /// The key's id.
    Id,
    /// The agent the key belongs to.
    Agent,
    /// The public key: 32 bytes, never a private key.
    Public,
    /// The time the key starts.
    Start,
    /// The transaction of the act that began the key.
    Tx,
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

impl Iden for KeyColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::OriginKeys.name(),
            Self::Wall => shared::WALL,
            Self::Origin => "origin_id",
            Self::Id => "key_id",
            Self::Agent => "agent_id",
            Self::Public => "public_key",
            Self::Start => "starts_at",
            Self::Tx => shared::TX,
            Self::OrderedBy => "ordered_by",
            Self::Name => "key_name",
            Self::Reason => "key_reason",
            Self::Tag => "key_tag",
            Self::Role => "key_role",
        }
    }
}

impl KeyColumn {
    /// The step that gives the origin keys table its metadata columns, each absent on a key row a build before it wrote: the
    /// table keeps the statements of the steps before, so the columns are added by a step of their own (ADR 0004 expand,
    /// migrate, contract).
    #[must_use]
    pub fn add_meta() -> TableAlterStatement {
        Table::alter()
            .table(KeyColumn::Table)
            .add_column(Kind::Id.absent_column(KeyColumn::OrderedBy))
            .add_column(Kind::Text.absent_column(KeyColumn::Name))
            .add_column(Kind::Text.absent_column(KeyColumn::Reason))
            .add_column(Kind::Text.absent_column(KeyColumn::Tag))
            .add_column(Kind::Text.absent_column(KeyColumn::Role))
            .to_owned()
    }
}

/// The names of the key table's key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyConstraint {
    /// A key within its wall.
    Key,
}

impl Iden for KeyConstraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "origin_keys_key",
        }
    }
}
