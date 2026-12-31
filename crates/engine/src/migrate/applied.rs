//! Running a migrator's steps under its lock.

use super::compat::Compat;
use super::recorded::Recorded;
use crate::refusal::Refusal;
use sea_query::Iden;
use sqlx::Postgres;
use sqlx::migrate::{Migrate, Migrator};
use sqlx::pool::PoolConnection;
use sqlx::postgres::PgPool;

/// Apply a migrator's steps on the database of `pool`, as `Walls::apply` states: the record's, the key service's and the secrets'
/// alike, the one door every migrator passes. Under the migrator's lock the database is first asked whether this build may run
/// on it (`Compat::admit`), so a build that does not hold a breaking step of the database is refused before any step is applied.
///
/// # Errors
/// As `Walls::apply`; `MigrationBreaking` for a database that holds a breaking step the migrator does not.
pub(crate) async fn applied(pool: &PgPool, migrator: &Migrator) -> Result<(), Refusal> {
    ran(locked(pool, migrator).await?, migrator).await
}

/// A session of `pool`'s database alone in changing its schema: it holds the migrator's lock, the database's advisory lock, so every
/// other build and process that takes it waits. The session is closed when it is dropped, so the lock is freed with it at any refusal.
///
/// # Errors
/// The migrator's refusal of the lock; the database library's refusal, typed.
pub(crate) async fn alone(pool: &PgPool) -> Result<PoolConnection<Postgres>, Refusal> {
    let mut connection = pool.acquire().await?;
    connection.close_on_drop();
    connection.lock().await.map_err(|refused| Refusal::of_migrate(&refused))?;
    Ok(connection)
}

/// The lock of a session `alone` gave, released.
///
/// # Errors
/// The migrator's refusal of the release.
pub(crate) async fn shared(mut connection: PoolConnection<Postgres>) -> Result<(), Refusal> {
    connection.unlock().await.map_err(|refused| Refusal::of_migrate(&refused))
}

/// A session of `pool`'s database holding the migrator's lock (`alone`), with the migrations table made and this build admitted on the database
/// (`Compat::admit`): what its owner reads on it before `ran` is read with no other build applying a step, since the lock is the
/// migrator's own (the database's advisory lock, which one session may take twice), so the admission, a read after it and the run are
/// one hold. The session is closed when it is dropped, so a lock left held by a refusal at any point is freed with it.
///
/// # Errors
/// The migrator's refusal of the lock or of its table; as `Compat::admit`.
pub(crate) async fn locked(pool: &PgPool, migrator: &Migrator) -> Result<PoolConnection<Postgres>, Refusal> {
    let mut connection = alone(pool).await?;
    connection.ensure_migrations_table(Recorded::Table.unquoted()).await.map_err(|refused| Refusal::of_migrate(&refused))?;
    Compat::admit(&mut connection, migrator).await?;
    Ok(connection)
}

/// Run the migrator's steps on the session `locked` gave and release its lock.
///
/// # Errors
/// The migrator's refusal, one variant for each cause it names, or the database's own refusal of a step.
pub(crate) async fn ran(mut connection: PoolConnection<Postgres>, migrator: &Migrator) -> Result<(), Refusal> {
    migrator.run(&mut *connection).await.map_err(|refused| Refusal::of_migrate(&refused))?;
    shared(connection).await
}
