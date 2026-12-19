//! A database transaction held to one wall.

use super::selected::Selected;
use crate::refusal::Refusal;
use base::id::Uuid;
use sqlx::postgres::{PgConnection, PgPool, PgRow, Postgres};
use sqlx::{Connection, Transaction};
use store::policy::{Sees, held_to};

/// A database transaction held to one wall (design.md E6; founder, 2026-12-17: "ok. RLS must be very enforced."): it is made only by
/// `snapshot` and `batch`, each of which begins it and sets its wall in one statement (`store::policy::held_to`), so no transaction of
/// this type stands without its wall, and every statement on a wall's rows takes one. The setting ends with the transaction, so a
/// pooled connection carries no wall to the next.
#[derive(Debug)]
pub struct Walled<'c> {
    wall: Uuid,
    transaction: Transaction<'c, Postgres>,
}

impl Walled<'static> {
    /// Begin a transaction of `wall` on a connection of `pool` whose every select reads one snapshot, so a read of several tables
    /// never sees one table after a commit and another before it (founder, 2026-11-25: "yes. fix it"; Postgres's default, READ
    /// COMMITTED, gave each select its own commit point, and `Record::read` refused a stored command whose block it had read before
    /// the act committed, `CommandUnsealed`).
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub(crate) async fn snapshot(pool: &PgPool, wall: Uuid) -> Result<Self, Refusal> {
        Ok(Self { wall, transaction: pool.begin_with(held_to(&Sees::Snapshot, wall)).await? })
    }
}

impl<'c> Walled<'c> {
    /// Begin the transaction of a batch of `wall` on `connection`.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub(crate) async fn batch(connection: &'c mut PgConnection, wall: Uuid) -> Result<Self, Refusal> {
        Ok(Self { wall, transaction: connection.begin_with(held_to(&Sees::Commits, wall)).await? })
    }

    /// The wall the transaction serves.
    #[must_use]
    pub(crate) const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The connection inside the transaction: what a statement on the wall's rows is sent on.
    pub(crate) fn connection(&mut self) -> &mut PgConnection {
        &mut self.transaction
    }

    /// The rows `select` reads inside the transaction, as the database returned them.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub(crate) async fn rows(&mut self, select: &Selected) -> Result<Vec<PgRow>, Refusal> {
        Ok(select.bound().fetch_all(self.connection()).await?)
    }

    /// Commit: every statement of the transaction becomes visible together.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub(crate) async fn commit(self) -> Result<(), Refusal> {
        Ok(self.transaction.commit().await?)
    }

    /// Roll back: no statement of the transaction remains.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub(crate) async fn rollback(self) -> Result<(), Refusal> {
        Ok(self.transaction.rollback().await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::KeyService;
    use crate::store::{Prepared, Work};
    use sqlx::Row as _;
    use sqlx::postgres::PgPoolOptions;
    use std::sync::Arc;
    use store::policy::{serving, value};

    fn shown(refused: impl std::fmt::Debug) -> String {
        format!("{refused:?}")
    }

    /// A pool of one connection, so each transaction of a test runs on the connection the one before it used. The setting is read
    /// alone: no table is made and no row is written.
    async fn one_connection() -> Result<PgPool, String> {
        PgPoolOptions::new().max_connections(1).connect(&fixture::lane::database_url()?).await.map_err(shown)
    }

    /// The setting as a statement on `connection` reads it.
    async fn set_on(connection: &mut PgConnection) -> Result<Option<String>, String> {
        let read = Prepared::of(serving(), Vec::new()).map_err(shown)?;
        read.bound().fetch_one(connection).await.map_err(shown)?.try_get::<Option<String>, usize>(0).map_err(shown)
    }

    /// `transaction` is held to `wall` in the database.
    async fn holds(what: &str, transaction: &mut Walled<'_>, wall: Uuid) -> Result<(), String> {
        let read = set_on(transaction.connection()).await?;
        if transaction.wall() == wall && read == Some(value(wall)) { Ok(()) } else { Err(format!("{what}: want the wall {wall}, got {read:?}")) }
    }

    /// The pool's connection, outside a transaction, names no wall: the setting was never made or went with its transaction, which
    /// Postgres reads back as absent or as no text.
    async fn names_none(what: &str, pool: &PgPool) -> Result<(), String> {
        let mut connection = pool.acquire().await.map_err(shown)?;
        match set_on(&mut connection).await?.as_deref() {
            None | Some("") => Ok(()),
            Some(left) => Err(format!("{what}: the connection still names {left}")),
        }
    }

    fn run(check: impl Future<Output = Result<(), String>>) -> Result<(), String> {
        tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(shown)?.block_on(check)
    }

    #[test]
    fn isolated_every_kind_of_transaction_names_its_wall_and_leaves_none_behind() -> Result<(), String> {
        run(async {
            let pool = one_connection().await?;
            names_none("a new connection", &pool).await?;
            let wall = base::id::issue();

            let mut read = Walled::snapshot(&pool, wall).await.map_err(shown)?;
            holds("a read", &mut read, wall).await?;
            read.rollback().await.map_err(shown)?;
            names_none("after a read rolled back", &pool).await?;

            let mut link = pool.acquire().await.map_err(shown)?;
            let mut batch = Walled::batch(&mut link, wall).await.map_err(shown)?;
            holds("a batch", &mut batch, wall).await?;
            batch.commit().await.map_err(shown)?;
            drop(link);
            names_none("after a batch committed", &pool).await?;

            // A batch dropped part way, as one whose statement the database refused is.
            let mut link = pool.acquire().await.map_err(shown)?;
            let mut dropped = Walled::batch(&mut link, wall).await.map_err(shown)?;
            holds("a batch to be dropped", &mut dropped, wall).await?;
            drop(dropped);
            drop(link);
            names_none("after a batch dropped", &pool).await?;

            let keys: Arc<dyn KeyService> = crate::keys::empty();
            let _made = keys.found(wall).await.map_err(shown)?;
            let mut work = Work::begin(&pool, wall, &keys).await.map_err(shown)?;
            holds("a work", &mut work.transaction, wall).await?;
            work.commit().await.map_err(shown)?;
            names_none("after a work committed", &pool).await?;
            let mut around = Work::begin_around(&pool, wall, &keys).await.map_err(shown)?;
            holds("a work that reads around", &mut around.transaction, wall).await?;
            around.rollback().await.map_err(shown)?;
            names_none("after a work rolled back", &pool).await
        })
    }

    #[test]
    fn isolated_two_walls_on_one_connection_each_name_their_own() -> Result<(), String> {
        run(async {
            let pool = one_connection().await?;
            let (a, b) = (base::id::issue(), base::id::issue());
            for round in 0..3 {
                let mut link = pool.acquire().await.map_err(shown)?;
                let mut written = Walled::batch(&mut link, a).await.map_err(shown)?;
                holds(&format!("round {round}, the write of a"), &mut written, a).await?;
                written.commit().await.map_err(shown)?;
                drop(link);
                let mut read = Walled::snapshot(&pool, b).await.map_err(shown)?;
                holds(&format!("round {round}, the read of b"), &mut read, b).await?;
                read.rollback().await.map_err(shown)?;
            }
            names_none("after both", &pool).await
        })
    }
}
