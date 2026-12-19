//! A statement with its own values bound to it.

use super::prepared::Prepared;
use super::selected::Selected;

impl Prepared {
    /// The statement with every value bound to it, ready to run: a select or a count, which carry no tag of their own.
    pub(crate) fn bound(&self) -> sqlx::query::Query<'_, sqlx::postgres::Postgres, sqlx::postgres::PgArguments> {
        Self::binding(&self.sql, self.params.iter().cloned())
    }
}

impl Selected {
    /// The select with every value bound to it, ready to run.
    pub(crate) fn bound(&self) -> sqlx::query::Query<'_, sqlx::postgres::Postgres, sqlx::postgres::PgArguments> {
        self.prepared.bound()
    }
}
