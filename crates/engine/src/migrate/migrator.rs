//! The migrator of a list of steps.

use super::recorded::Recorded;
use sea_query::Iden;
use sqlx::migrate::{Migration, Migrator};
use std::borrow::Cow;

/// The migrator that runs `steps`, the record's, the key service's and the secrets' alike: the one place its settings are stated. A step
/// the database holds and `steps` does not is worked beside (`Compat::admit` refuses a breaking one before any step is run); the run
/// holds the database's lock; each step runs in a transaction; the steps applied are recorded in `Recorded::Table`; no schema is made.
#[must_use]
pub fn migrator_of(steps: Vec<Migration>) -> Migrator {
    Migrator {
        migrations: Cow::Owned(steps),
        ignore_missing: true,
        locking: true,
        no_tx: false,
        table_name: Cow::Owned(Recorded::Table.unquoted().to_owned()),
        create_schemas: Cow::Owned(Vec::new()),
    }
}
