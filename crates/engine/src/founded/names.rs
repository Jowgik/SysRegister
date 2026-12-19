//! The names the founded walls table is written with.

use sea_query::Iden;
use store::stored::shared;

/// The names of the founded walls table's columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FoundedColumn {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The transaction of its founding act.
    Transaction,
}

impl Iden for FoundedColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => store::table::Unsealed::FoundedWalls.name(),
            Self::Wall => shared::WALL,
            Self::Transaction => shared::TX,
        }
    }
}
