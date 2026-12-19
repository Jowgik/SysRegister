//! Names the destroyed keys table with its column.

use sea_query::Iden;

/// The destroyed keys table: one row for each wall key destroyed, naming its wall. A key is destroyed by this new row, never
/// by a change to its own (core-rules.md, bar 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DestroyedColumn {
    /// The table itself.
    Table,
    /// The wall whose key is destroyed: once for each wall, and only a wall the keys table holds.
    Wall,
}

impl Iden for DestroyedColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => store::table::Unsealed::WallKeysDestroyed.name(),
            Self::Wall => store::stored::shared::WALL,
        }
    }
}
