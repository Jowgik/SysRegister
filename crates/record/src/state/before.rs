//! What a version is made after.

use super::version_row::VersionRow;

/// What a version is made after: nothing, for a unit's first version, or the stored row of the version before it.
#[derive(Debug, Clone)]
pub enum Before<'a, B> {
    /// The unit has no version before this one.
    First,
    /// The version before this one.
    After(&'a VersionRow<B>),
}
