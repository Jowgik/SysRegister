//! The names the nodes table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The nodes table and its columns: one row per node, written once.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Column {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The node's id.
    Id,
    /// The name of the kind the node is realized under: every node has one, so the column is not null.
    Kind,
    /// The version of that kind, not null with it.
    KindVersion,
}

impl Iden for Column {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::Nodes.name(),
            Self::Wall => shared::WALL,
            Self::Id => "id",
            Self::Kind => "kind",
            Self::KindVersion => "kind_version",
        }
    }
}
