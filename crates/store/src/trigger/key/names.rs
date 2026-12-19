//! The names the key table is written with.

use crate::stored::shared;
use sea_query::Iden;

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
        }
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
