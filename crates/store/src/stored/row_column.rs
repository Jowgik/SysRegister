//! The columns every table holds.

use crate::stored::shared;
use sea_query::Iden;

/// The columns every table holds, whatever the unit: the wall a row belongs to, which the key of its tag is found by, and its
/// tag (design.md E4). The one name of each, never a column of a unit's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowColumn {
    /// The wall.
    Wall,
    /// The tag.
    Tag,
}

impl Iden for RowColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Wall => shared::WALL,
            Self::Tag => shared::TAG,
        }
    }
}
