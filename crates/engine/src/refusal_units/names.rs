//! The names of the refusal units table's columns and keys.

use sea_query::Iden;
use store::stored::shared;

/// The names of the refusal units table's columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RefusalUnitColumn {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The transaction of the refusal.
    Tx,
    /// The row's place among the units the refusal names, from 1.
    Line,
    /// The unit or the node that blocks the move.
    Unit,
    /// What it breaks of the version moved to, as `Breaks` writes its bytes.
    Breaks,
}

impl Iden for RefusalUnitColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => store::table::Unsealed::RefusalUnits.name(),
            Self::Wall => shared::WALL,
            Self::Tx => shared::TX,
            Self::Line => shared::LINE,
            Self::Unit => "unit_id",
            Self::Breaks => "breaks",
        }
    }
}

/// The names of the refusal units table's keys and checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusalUnitConstraint {
    /// One row for each line of a refusal.
    Key,
    /// A row names a transaction of its wall.
    Transaction,
    /// A line is 1 or more.
    LineFromOne,
}

impl Iden for RefusalUnitConstraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "refusal_units_key",
            Self::Transaction => "refusal_units_transaction",
            Self::LineFromOne => "refusal_units_line_from_one",
        }
    }
}
