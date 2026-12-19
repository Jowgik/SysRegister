//! The names the paths table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The table of paths and its columns: an enum, so no column is named by loose text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Column {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The transaction the path belongs to.
    Transaction,
    /// The path's line, from 1.
    Line,
    /// The measure.
    Measure,
    /// The amount, in whole minor units.
    Amount,
    /// The unit the amount leaves.
    From,
    /// The unit the amount reaches.
    To,
}

impl Iden for Column {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::Paths.name(),
            Self::Wall => shared::WALL,
            Self::Transaction => "transaction_id",
            Self::Line => shared::LINE,
            Self::Measure => "measure_id",
            Self::Amount => "amount",
            Self::From => "from_unit_id",
            Self::To => "to_unit_id",
        }
    }
}

/// The names of the paths table's keys and checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraint {
    /// A line within its transaction.
    Key,
    /// A path's transaction exists.
    Transaction,
    /// Lines start at 1.
    LineFromOne,
}

impl Iden for Constraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "paths_key",
            Self::Transaction => "paths_transaction",
            Self::LineFromOne => "paths_line_from_one",
        }
    }
}
