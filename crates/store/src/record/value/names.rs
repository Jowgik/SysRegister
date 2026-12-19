//! The names the holdings table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The names of the holdings table: a row is one unit's net in one measure in one transaction, with the balance after it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum HoldingColumn {
    /// The table.
    Table,
    /// The wall.
    Wall,
    /// The unit that holds.
    Unit,
    /// The measure.
    Measure,
    /// The line's amount.
    Amount,
    /// The balance after the line.
    Balance,
    /// The transaction.
    Tx,
    /// The line within the transaction.
    Line,
    /// The table's key: a line once in its transaction.
    Key,
    /// A holding names a unit of its wall.
    UnitKey,
    /// The lookup of a unit's holdings by measure, which the read of the current holding of each unit and measure walks.
    Current,
    /// A line number starts at 1.
    LineFromOne,
}

impl Iden for HoldingColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::Holdings.name(),
            Self::Wall => shared::WALL,
            Self::Unit => "unit_id",
            Self::Measure => "measure_id",
            Self::Amount => "amount",
            Self::Balance => "balance",
            Self::Tx => shared::TX,
            Self::Line => shared::LINE,
            Self::Key => "holdings_key",
            Self::UnitKey => "holdings_unit",
            Self::Current => "holdings_current",
            Self::LineFromOne => "holdings_line_from_one",
        }
    }
}
