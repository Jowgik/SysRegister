//! The names the key end table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The names of the key end table's columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EndColumn {
    /// The table itself.
    Table,
    /// The wall the key belongs to.
    Wall,
    /// The key it ends.
    Key,
    /// The time the key ends.
    At,
    /// The transaction of the act that ended the key.
    Tx,
}

impl Iden for EndColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::OriginKeyEnds.name(),
            Self::Wall => shared::WALL,
            Self::Key => "key_id",
            Self::At => "ends_at",
            Self::Tx => shared::TX,
        }
    }
}

/// The names of the key end table's keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EndConstraint {
    /// A key ends once.
    Key,
    /// An end names a key of its wall.
    Names,
}

impl Iden for EndConstraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "origin_key_ends_key",
            Self::Names => "origin_key_ends_names",
        }
    }
}
