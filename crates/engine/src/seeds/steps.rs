//! The steps that make the secrets database.

use super::secret::Secret;
use super::secret_column::SecretColumn;
use super::webhook::WebhookColumn;
use crate::migrate::{Compat, applied};
use crate::refusal::Refusal;
use sea_query::{Index, PostgresQueryBuilder, Table};
use sqlx::migrate::{Migration, Migrator};
use sqlx::postgres::PgPool;
use std::borrow::Cow;
use store::stored::Kind;

impl Secret {
    /// The one step that makes the secret's table, as sea-query builds it.
    fn step(&self, version: i64, what: &'static str) -> Migration {
        let mut table = Table::create();
        let _table = table
            .table(SecretColumn::Table(self.clone()))
            .col(Kind::Id.column(SecretColumn::Product))
            .col(Kind::Leaf.column(SecretColumn::Bytes(self.clone())))
            .primary_key(Index::create().col(SecretColumn::Product));
        Compat::Compatible.recorded_from(version, what, table.build(PostgresQueryBuilder), VERDICT)
    }
}

/// The secrets database's step that gives the recorded migration row its verdict column; every step before it states Compatible.
const VERDICT: i64 = 3;

/// The steps of the secrets database, as migrations, without the migrator that runs them (`migrator`); a caller that must run
/// them goes through `Walls::apply`, the one door. A step the database holds and this list does not is worked beside unless it
/// is marked breaking (`Compat`, read by `migrate::applied`). This list states `Compatible` for every step, and the
/// verdict column step records that for each row (`VERDICT`).
#[must_use]
pub fn migrations() -> Vec<Migration> {
    vec![
        Secret::Seed.step(1, "sealer seeds"),
        Secret::Password.step(2, "product logins"),
        Compat::column_step(VERDICT, "migration verdict", [(1, Compat::Compatible), (2, Compat::Compatible)]),
        webhook_step(4, "webhook seeds"),
    ]
}

/// The one step that makes the webhook seeds table, as sea-query builds it.
fn webhook_step(version: i64, what: &'static str) -> Migration {
    let mut table = Table::create();
    let _table = table
        .table(WebhookColumn::Table)
        .col(Kind::Id.column(WebhookColumn::Key))
        .col(Kind::Id.column(WebhookColumn::Product))
        .col(Kind::Leaf.column(WebhookColumn::Seed))
        .primary_key(Index::create().col(WebhookColumn::Key));
    Compat::Compatible.recorded_from(version, what, table.build(PostgresQueryBuilder), VERDICT)
}

/// The migrator of the secrets database. Crate-visible: `Walls` is the only run door.
#[must_use]
pub(crate) fn migrator() -> Migrator {
    Migrator {
        migrations: Cow::Owned(migrations()),
        ignore_missing: true,
        locking: true,
        no_tx: false,
    }
}

/// Apply the steps of the secrets database `secrets` (`migrator`), each once.
///
/// # Errors
/// As `Walls::apply`.
pub async fn migrate(secrets: &PgPool) -> Result<(), Refusal> {
    applied(secrets, &migrator()).await
}
