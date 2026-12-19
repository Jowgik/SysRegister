//! The create step a marker gives a table.

/// The create step a marker gives a table: its case, its number, where it is kept, its verdict for an earlier build, its
/// description and the builder of its statement, as the marker states them.
#[derive(Debug)]
pub struct Create {
    pub(super) case: String,
    pub(super) number: i64,
    pub(super) kept: String,
    pub(super) compat: String,
    pub(super) description: String,
    pub(super) builder: String,
}
