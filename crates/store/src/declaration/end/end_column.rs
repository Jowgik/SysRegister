//! The names of the columns of a table of ends.

use crate::stored::shared;
use sea_query::Iden;

/// The names of the columns of a table of ends.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EndColumn {
    /// The wall.
    Wall,
    /// The transaction that ended.
    Tx,
    /// The line within the transaction.
    Line,
    /// The transaction of the declaration ended.
    EndsTx,
    /// The line of the declaration ended.
    EndsLine,
}

impl Iden for EndColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Wall => shared::WALL,
            Self::Tx => shared::TX,
            Self::Line => shared::LINE,
            Self::EndsTx => "ends_tx_id",
            Self::EndsLine => "ends_line",
        }
    }
}
