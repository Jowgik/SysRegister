//! The names of the commands table's columns and keys.

use sea_query::Iden;
use store::stored::shared;

/// The names of the commands table's columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CommandColumn {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The transaction the command's act made.
    Tx,
    /// The command, as `Command::encode` gives it.
    Command,
}

impl Iden for CommandColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => store::table::Table::Commands.name(),
            Self::Wall => shared::WALL,
            Self::Tx => shared::TX,
            Self::Command => "command",
        }
    }
}

/// The names of the commands table's keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandConstraint {
    /// One command for each act.
    Key,
    /// A command names a transaction of its wall.
    Transaction,
}

impl Iden for CommandConstraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "commands_key",
            Self::Transaction => "commands_transaction",
        }
    }
}
