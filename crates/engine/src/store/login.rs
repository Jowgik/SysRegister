//! Preparing a fixed statement the engine wrote itself.

use super::prepared::Prepared;
use crate::refusal::Refusal;

impl Prepared {
    /// One of the four statements of a product's login, which sea-query builds none of (ADR 0002): the one door for a statement the
    /// engine wrote itself, and it takes only `logins::Statement`, whose names are made from a product's id.
    ///
    /// # Errors
    /// `StatementTooWide` past `PARAMETERS` values, which a statement with none is not.
    pub(crate) fn login(statement: &crate::logins::Statement) -> Result<Self, Refusal> {
        Self::of(statement.text(), Vec::new())
    }
}
