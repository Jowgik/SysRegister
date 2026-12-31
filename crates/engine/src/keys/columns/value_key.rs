//! Names the personal value keys table with its columns.

use sea_query::Iden;

/// The personal value keys table of the key service's own database (ADR 0005, Asked 2: a separate database), and its columns: one
/// row for each personal value, its data key wrapped under the wall's wrapping key. Erasure deletes the row; the value's
/// ciphertext stays in the record and no longer opens (design.md section 10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueKeyColumn {
    /// The table itself.
    Table,
    /// The wall the value belongs to: a wall the keys table holds.
    Wall,
    /// The value's identity, as `ValueId::encode` gives it.
    Value,
    /// The value's data key, wrapped under the wall's wrapping key.
    Wrapped,
}

impl Iden for ValueKeyColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => store::table::Unsealed::PersonalValueKeys.name(),
            Self::Wall => store::stored::shared::WALL,
            Self::Value => "value",
            Self::Wrapped => "wrapped_key",
        }
    }
}
