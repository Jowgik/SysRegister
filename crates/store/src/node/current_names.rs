//! The names the node current table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The node current table and its columns: one row per version of a node, written with the version, so the row of a node's
/// last version names its current state (founder-rulings.md, Decided 2026-11-14b, C); no row is updated.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CurrentColumn {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The node.
    Node,
    /// The last version.
    Version,
    /// The last version's leaf.
    Leaf,
    /// The transaction that wrote the version: the key the seal covers the row by.
    Tx,
}

impl Iden for CurrentColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::NodeCurrent.name(),
            Self::Wall => shared::WALL,
            Self::Node => "node_id",
            Self::Version => "version",
            Self::Leaf => shared::LEAF,
            Self::Tx => shared::TX,
        }
    }
}
