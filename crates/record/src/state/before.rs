//! What a version is made after.

use super::version_row::VersionRow;

/// What a version is made after: nothing, for a unit's first version, or the stored row of the version before it.
#[derive(Debug)]
pub enum Before<'a, B> {
    /// The unit has no version before this one.
    First,
    /// The version before this one.
    After(&'a VersionRow<B>),
}

/// It lends a row and owns none, so it is cloned whatever the row's mark `B` is; a derive would ask `B: Clone`.
impl<B> Clone for Before<'_, B> {
    fn clone(&self) -> Self {
        match self {
            Self::First => Self::First,
            Self::After(row) => Self::After(row),
        }
    }
}
