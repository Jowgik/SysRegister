//! Building a step as the migrator takes it.

use super::compat::Compat;
use super::recorded::Recorded;
use crate::store::Prepared;
use sea_query::{ColumnDef, PostgresQueryBuilder, Table};
use sqlx::migrate::{Migration, MigrationType};
use std::borrow::Cow;

impl Compat {
    /// The step `number` as the migrator takes it, with its own description.
    #[must_use]
    pub fn migration(&self, number: i64, description: &str, sql: String) -> Migration {
        Migration::new(number, Cow::Owned(description.to_owned()), MigrationType::Simple, Prepared::checked(sql), false)
    }

    /// The step `number` as the migrator takes it on a database whose recorded row has the verdict column (the step `from`):
    /// the step sets the column's default to its own verdict just before the migrator inserts its row, so the row carries the
    /// verdict the step states. A step before `from` keeps the statement it was shipped with.
    #[must_use]
    pub fn recorded_from(&self, number: i64, description: &str, sql: String, from: i64) -> Migration {
        if number < from {
            return self.migration(number, description, sql);
        }
        let mut set = Table::alter();
        let _column = set.table(Recorded::Table).modify_column(ColumnDef::new(Recorded::Compat).default(self.word()));
        let recorded = format!("{sql}; {}", set.build(PostgresQueryBuilder));
        self.migration(number, description, recorded)
    }
}
