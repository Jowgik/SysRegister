//! Preparing a typed statement of sea-query.

use super::prepared::Prepared;
use super::selected::Selected;
use crate::refusal::Refusal;
use sea_query::{DeleteStatement, InsertStatement, PostgresQueryBuilder, SelectStatement, TableCreateStatement};

impl Prepared {
    /// The insert of a statement a unit built.
    ///
    /// # Errors
    /// `StatementTooWide` past `PARAMETERS` values; `ValueNotBound` or `ValueOutOfRange` when the statement carries a value the contract does not bind.
    pub(crate) fn delete(statement: &DeleteStatement) -> Result<Self, Refusal> {
        let (sql, values) = statement.build(PostgresQueryBuilder);
        Self::of(sql, values.0)
    }

    pub(crate) fn insert(statement: &InsertStatement) -> Result<Self, Refusal> {
        let (sql, values) = statement.build(PostgresQueryBuilder);
        Self::of(sql, values.0)
    }

    /// The select of a statement a unit or the engine built.
    ///
    /// # Errors
    /// `StatementTooWide` past `PARAMETERS` values; `ValueNotBound` or `ValueOutOfRange` when the statement carries a value the contract does not bind.
    /// The create of a kept table (`::store::kept::create`), built by sea-query; it carries no value.
    ///
    /// # Errors
    /// `StatementTooWide` past `PARAMETERS` values, which a statement with none is not.
    pub(crate) fn create(statement: &TableCreateStatement) -> Result<Self, Refusal> {
        Self::of(statement.build(PostgresQueryBuilder), Vec::new())
    }

    pub(crate) fn select(statement: &SelectStatement) -> Result<Selected, Refusal> {
        let (sql, values) = statement.build(PostgresQueryBuilder);
        Ok(Selected { prepared: Self::of(sql, values.0)?, statement: statement.clone() })
    }
}
