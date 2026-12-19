//! The insert of rows of one table.

use sea_query::Value;

/// The insert of rows of one table, built by sea-query: each row's values, then its tag's slot. The statement is built before any
/// key is in reach, so each slot holds an absent leaf, and the engine, which holds the wall key, puts the tag there as it sends the
/// rows (`engine::store::Prepared`). Where each slot is, and the leaf its tag is made over, are the insert's own, set as it is
/// built (`slots`), so no value is read back to find a slot.
#[derive(Debug, Clone)]
pub struct Insert {
    pub(super) sql: String,
    pub(super) values: Vec<Value>,
    pub(super) slots: Vec<(usize, [u8; 32])>,
}

impl Insert {
    /// The statement's text.
    #[must_use]
    pub fn sql(&self) -> &str {
        &self.sql
    }

    /// The statement's values, each slot an absent leaf.
    #[must_use]
    pub fn values(&self) -> &[Value] {
        &self.values
    }

    /// Each tag's slot: its place among `values` and the leaf the tag is made over.
    #[must_use]
    pub fn slots(&self) -> &[(usize, [u8; 32])] {
        &self.slots
    }
}
