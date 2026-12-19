//! Names the wall keys table with its columns.

use sea_query::Iden;

/// The wall keys table of the key service's own database (ADR 0005, Asked 2: a separate database), and its columns: one row
/// for each wall, written once when the wall is founded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WallKeyColumn {
    /// The table itself.
    Table,
    /// The wall the key is of: one row for each wall.
    Wall,
    /// The key's 32-byte secret.
    Secret,
}

impl Iden for WallKeyColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => store::table::Unsealed::WallKeys.name(),
            Self::Wall => store::stored::shared::WALL,
            Self::Secret => "secret",
        }
    }
}
