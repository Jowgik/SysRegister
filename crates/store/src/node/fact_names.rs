//! The names the node facts table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The node facts table and its columns: the facts each version states.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FactColumn {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The node.
    Node,
    /// The version that states the fact.
    Version,
    /// The attribute.
    Attribute,
    /// The number of the value's fact type.
    FactType,
    /// The value's bytes.
    Value,
    /// Whether the version asserts the fact (true) or takes it back (false).
    Stance,
    /// The transaction that wrote the version: the key the seal covers the row by.
    Tx,
}

impl Iden for FactColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::NodeFacts.name(),
            Self::Wall => shared::WALL,
            Self::Node => "node_id",
            Self::Version => "version",
            Self::Attribute => "attribute_id",
            Self::FactType => "fact_type",
            Self::Value => "value_bytes",
            Self::Stance => "stance",
            Self::Tx => shared::TX,
        }
    }
}
