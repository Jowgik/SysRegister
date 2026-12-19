//! The names the measure declarations table is written with.

use crate::stored::shared;
use sea_query::Iden;

impl MeasureColumn {
    /// The columns of a row, in the order a row is written and read.
    pub fn row() -> impl Iterator<Item = Self> {
        [Self::Wall, Self::Tx, Self::Line, Self::Measure].into_iter()
    }
}

/// The names of the measure declarations table.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MeasureColumn {
    /// The table.
    Table,
    /// The wall.
    Wall,
    /// The transaction that declared.
    Tx,
    /// The line within the transaction.
    Line,
    /// The measure.
    Measure,
    /// The table's key: a line once in its transaction.
    Key,
    /// A line number starts at 1.
    LineFromOne,
}

impl Iden for MeasureColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::Measures.name(),
            Self::Wall => shared::WALL,
            Self::Tx => shared::TX,
            Self::Line => shared::LINE,
            Self::Measure => "measure_id",
            Self::Key => "measures_key",
            Self::LineFromOne => "measures_line_from_one",
        }
    }
}
