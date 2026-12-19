//! The names the node versions table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The node versions table and its columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum VersionColumn {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The node.
    Node,
    /// The version, from 1.
    Version,
    /// The transaction that made it.
    Tx,
    /// When it was made.
    Time,
    /// The leaf of the node's chain at this version.
    Leaf,
}

impl Iden for VersionColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::NodeVersions.name(),
            Self::Wall => shared::WALL,
            Self::Node => "node_id",
            Self::Version => "version",
            Self::Tx => shared::TX,
            Self::Time => "at",
            Self::Leaf => shared::LEAF,
        }
    }
}
