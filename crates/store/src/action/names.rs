//! The names the actions table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The actions table and its columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Column {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The action's id.
    Id,
    /// The trigger that started it.
    Trigger,
    /// The act's node.
    Node,
    /// The writer's time.
    Time,
    /// The act's transaction.
    Transaction,
    /// The name of the kind the action is realized under.
    Kind,
    /// The version of that kind.
    KindVersion,
    /// The action's leaf.
    Leaf,
}

impl Iden for Column {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::Actions.name(),
            Self::Wall => shared::WALL,
            Self::Id => "id",
            Self::Trigger => "trigger_id",
            Self::Node => "node_id",
            Self::Time => "at",
            Self::Transaction => shared::TX,
            Self::Kind => "kind",
            Self::KindVersion => "kind_version",
            Self::Leaf => shared::LEAF,
        }
    }
}

/// The names of the table's keys and checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraint {
    /// An action within its wall.
    Key,
    /// One action at a node: an act has exactly one.
    OncePerNode,
    /// The action's trigger exists.
    Trigger,
    /// The action's node exists.
    Node,
}

impl Iden for Constraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "actions_key",
            Self::OncePerNode => "actions_once_per_node",
            Self::Trigger => "actions_trigger",
            Self::Node => "actions_node",
        }
    }
}
