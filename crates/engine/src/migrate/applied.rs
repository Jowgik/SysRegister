//! Running a migrator's steps under its lock.

use super::compat::Compat;
use crate::refusal::Refusal;
use sqlx::PgConnection;
use sqlx::migrate::{Migrate, Migrator};
use sqlx::postgres::PgPool;

/// Apply a migrator's steps on the database of `pool`, as `Walls::apply` states: the record's, the key service's and the secrets'
/// alike, the one door every migrator passes. Under the migrator's lock the database is first asked whether this build may run
/// on it (`Compat::admit`), so a build that does not hold a breaking step of the database is refused before any step is applied.
///
/// # Errors
/// As `Walls::apply`; `MigrationBreaking` for a database that holds a breaking step the migrator does not.
pub(crate) async fn applied(pool: &PgPool, migrator: &Migrator) -> Result<(), Refusal> {
    let mut connection = pool.acquire().await?;
    let ran = admitted_run(&mut connection, migrator).await;
    if ran.is_err() {
        // The session's lock is left held when a step or the admission refuses; ending the session frees it.
        connection.close_on_drop();
    }
    ran
}

/// Take the migrator's lock, ask the database whether this build may run, run the migrator's steps and release the lock. The
/// lock is the migrator's own (the database's advisory lock, which one session may take twice), so the admission and the run are
/// one hold: no other build applies a step between them.
async fn admitted_run(connection: &mut PgConnection, migrator: &Migrator) -> Result<(), Refusal> {
    connection.lock().await.map_err(|refused| Refusal::of_migrate(&refused))?;
    connection.ensure_migrations_table().await.map_err(|refused| Refusal::of_migrate(&refused))?;
    Compat::admit(connection, migrator).await?;
    migrator.run(&mut *connection).await.map_err(|refused| Refusal::of_migrate(&refused))?;
    connection.unlock().await.map_err(|refused| Refusal::of_migrate(&refused))
}
