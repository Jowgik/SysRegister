//! The names the grant nodes table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The grant nodes table and its columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Column {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The grant node.
    Node,
    /// The operation the node grants, by its number.
    Operation,
    /// What the holder may do with the grant besides calling the operation, as text; empty clauses are an open grant.
    Scope,
}

impl Iden for Column {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::GrantNodes.name(),
            Self::Wall => shared::WALL,
            Self::Node => "node_id",
            Self::Operation => "operation",
            Self::Scope => "scope",
        }
    }
}

/// The names of the table's keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraint {
    /// One row for each grant node.
    Key,
    /// The grant node is a node of the wall.
    Node,
}

impl Iden for Constraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "grant_nodes_key",
            Self::Node => "grant_nodes_node",
        }
    }
}
