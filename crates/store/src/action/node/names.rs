//! The names the act nodes table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The act nodes table and its columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Column {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The act's node.
    Node,
    /// The act's transaction.
    Transaction,
    /// The operation the act called, by its number: absent for a mixed set, which the bytes column holds, and for an act that
    /// called none.
    Operation,
    /// The level the act entered by, by its number.
    Level,
    /// The grant node the act used when it used one, absent for an act the gate withheld and for one that used several, which
    /// its bytes column holds.
    Grant,
    /// The number of the refusal a call of a kind the wall cannot call as named was refused with (`Called::Unheld`): absent
    /// for every other act.
    Unheld,
    /// The bytes column: a refused call of a kind's pass path (`base::Passed::passage_bytes`), present exactly when `Unheld`
    /// is, or a mixed act's operations and grants (or a single operation's several grants), when `Unheld` and `Operation` are
    /// absent or the act calls one operation with several grants.
    UnheldPath,
}

impl Iden for Column {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::ActNodes.name(),
            Self::Wall => shared::WALL,
            Self::Node => "node_id",
            Self::Transaction => shared::TX,
            Self::Operation => "operation",
            Self::Level => "level",
            Self::Grant => "grant_node",
            Self::Unheld => "unheld",
            Self::UnheldPath => "unheld_path",
        }
    }
}

/// The names of the table's keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraint {
    /// One row for each node.
    Key,
    /// One act node for each transaction.
    OncePerTransaction,
    /// The act node is a node of the wall.
    Node,
    /// The act node's transaction exists.
    Transaction,
    /// The grant the act used is a grant node of the wall.
    Grant,
}

impl Iden for Constraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "act_nodes_key",
            Self::OncePerTransaction => "act_nodes_once_per_transaction",
            Self::Node => "act_nodes_node",
            Self::Transaction => "act_nodes_transaction",
            Self::Grant => "act_nodes_grant",
        }
    }
}
