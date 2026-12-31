//! A database transaction held to one wall.

use super::prepared::Prepared;
use super::selected::Selected;
use crate::refusal::Refusal;
use base::id::Uuid;
use sqlx::postgres::{PgConnection, PgPool, PgRow, Postgres};
use sqlx::{Connection, Transaction};
use store::policy::{Sees, held_to};

/// A database transaction held to one wall (design.md E6; founder, 2026-12-17: "ok. RLS must be very enforced."): it is made only by
/// `snapshot`, `append` and `batch`, each of which begins it and sets its wall in one statement (`store::policy::held_to`), so no
/// transaction of this type stands without its wall, and every statement on a wall's rows takes one. The setting ends with the
/// transaction, so a pooled connection carries no wall to the next.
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
        Self::begun(pool, &Sees::Snapshot, wall).await
    }

    /// Begin a transaction of `wall` on a connection of `pool` for a caller that only appends: a line of the request log, a row of the
    /// founded walls, a webhook attempt that waits.
    ///
    /// # Errors
    /// As `begun`.
    pub(crate) async fn append(pool: &PgPool, wall: Uuid) -> Result<Self, Refusal> {
        Self::begun(pool, &Sees::Commits, wall).await
    }

    /// The one place a transaction begins for a caller that may be dropped, as the future of a request is when its client goes away.
    /// The beginning runs to its end in a task of its own: when the caller is dropped the task still ends, and the transaction it began
    /// is dropped with its result, which rolls it back. The library guards the same drop itself: it counts a transaction before the
    /// server answers its `BEGIN` and queues the rollback of a beginning dropped before that answer (sqlx-postgres 0.9.1,
    /// `PgTransactionManager::begin`).
    ///
    /// # Errors
    /// The database library's refusal, typed; `WorkerCrashed` when the task ended with no result.
    async fn begun(pool: &PgPool, sees: &Sees, wall: Uuid) -> Result<Self, Refusal> {
        let (pool, statement) = (pool.clone(), Prepared::checked(held_to(sees, wall)));
        let beginning = tokio::spawn(async move { pool.begin_with(statement).await });
        let transaction = beginning.await.map_err(|_lost| Refusal::WorkerCrashed)??;
        Ok(Self { wall, transaction })
    }
}

impl<'c> Walled<'c> {
    /// Begin the transaction of a batch of `wall` on `connection`, which the wall's writer keeps from batch to batch. The writer's own
    /// tasks alone call it, and no caller's end drops one part way; every other transaction begins by `begun`.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub(crate) async fn batch(connection: &'c mut PgConnection, wall: Uuid) -> Result<Self, Refusal> {
        Ok(Self { wall, transaction: connection.begin_with(Prepared::checked(held_to(&Sees::Commits, wall))).await? })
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
    use std::task::Poll;
    use store::policy::{serving, value};
    use support::failure::Failure;

    /// A pool of one connection, so each transaction of a test runs on the connection the one before it used. The setting is read
    /// alone: no table is made and no row is written.
    async fn one_connection() -> Result<PgPool, Failure> {
        Ok(PgPoolOptions::new().max_connections(1).connect(&fixture::lane::database_url()?).await?)
    }

    /// The setting as a statement on `connection` reads it.
    async fn set_on(connection: &mut PgConnection) -> Result<Option<String>, Failure> {
        let read = Prepared::of(serving(), Vec::new())?;
        Ok(read.bound().fetch_one(connection).await?.try_get::<Option<String>, usize>(0)?)
    }

    /// `transaction` is held to `wall` in the database.
    async fn holds(what: &str, transaction: &mut Walled<'_>, wall: Uuid) -> Result<(), Failure> {
        let read = set_on(transaction.connection()).await?;
        if transaction.wall() == wall && read == Some(value(wall)) { Ok(()) } else { Err(Failure::unequal("the wall the transaction names", &wall, &read).within(what)) }
    }

    /// The pool's connection, outside a transaction, names no wall: the setting was never made or went with its transaction, which
    /// Postgres reads back as absent or as no text.
    async fn names_none(what: &str, pool: &PgPool) -> Result<(), Failure> {
        let mut connection = pool.acquire().await?;
        match set_on(&mut connection).await?.as_deref() {
            None | Some("") => Ok(()),
            Some(left) => Err(Failure::unequal("the wall the connection still names", &"none", left).within(what)),
        }
    }

    fn run(check: impl Future<Output = Result<(), Failure>>) -> Result<(), Failure> {
        tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(check)
    }

    #[test]
    fn isolated_every_kind_of_transaction_names_its_wall_and_leaves_none_behind() -> Result<(), Failure> {
        run(async {
            let pool = one_connection().await?;
            names_none("a new connection", &pool).await?;
            let wall = base::id::issue();

            let mut read = Walled::snapshot(&pool, wall).await?;
            holds("a read", &mut read, wall).await?;
            read.rollback().await?;
            names_none("after a read rolled back", &pool).await?;

            let mut link = pool.acquire().await?;
            let mut batch = Walled::batch(&mut link, wall).await?;
            holds("a batch", &mut batch, wall).await?;
            batch.commit().await?;
            drop(link);
            names_none("after a batch committed", &pool).await?;

            // A batch dropped part way, as one whose statement the database refused is.
            let mut link = pool.acquire().await?;
            let mut dropped = Walled::batch(&mut link, wall).await?;
            holds("a batch to be dropped", &mut dropped, wall).await?;
            drop(dropped);
            drop(link);
            names_none("after a batch dropped", &pool).await?;

            let keys: Arc<dyn KeyService> = crate::keys::empty();
            let _made = keys.found(wall).await?;
            let mut work = Work::begin(&pool, wall, &keys).await?;
            holds("a work", &mut work.transaction, wall).await?;
            work.commit().await?;
            names_none("after a work committed", &pool).await?;
            let mut around = Work::begin_around(&pool, wall, &keys).await?;
            holds("a work that reads around", &mut around.transaction, wall).await?;
            around.rollback().await?;
            names_none("after a work rolled back", &pool).await
        })
    }

    /// `future` polled until it has waited `waits` times and dropped as it waits the last of them, or what it gave before that.
    async fn dropped_after<T>(waits: usize, future: impl Future<Output = T>) -> Option<T> {
        let mut future = Box::pin(future);
        let mut left = waits;
        std::future::poll_fn(|context| match (future.as_mut().poll(context), left.checked_sub(1)) {
            (Poll::Ready(value), _) => Poll::Ready(Some(value)),
            (Poll::Pending, None | Some(0)) => Poll::Ready(None),
            (Poll::Pending, Some(rest)) => {
                left = rest;
                Poll::Pending
            }
        })
        .await
    }

    /// The beginning `append` or `snapshot` makes, dropped at each point it waits on a pool of one connection, leaves that connection in
    /// no transaction: a statement sent on it next names no wall.
    #[test]
    fn isolated_a_beginning_dropped_at_each_await_point_leaves_its_connection_in_no_transaction() -> Result<(), Failure> {
        const POINTS: usize = 1_000;
        run(async {
            for appends in [false, true] {
                let pool = one_connection().await?;
                let wall = base::id::issue();
                let mut ended = false;
                for waits in 1..=POINTS {
                    let beginning = async { if appends { Walled::append(&pool, wall).await } else { Walled::snapshot(&pool, wall).await } };
                    if let Some(begun) = dropped_after(waits, beginning).await {
                        begun?.rollback().await?;
                        ended = true;
                        break;
                    }
                    names_none(&format!("appends {appends}, a beginning dropped after {waits} waits"), &pool).await?;
                }
                if !ended {
                    return Err(Failure::unequal("a beginning after these many waits", &"ended", &POINTS).within(&("appends", appends)));
                }
                names_none("after the beginning nobody dropped", &pool).await?;
            }
            Ok(())
        })
    }

    #[test]
    fn isolated_two_walls_on_one_connection_each_name_their_own() -> Result<(), Failure> {
        run(async {
            let pool = one_connection().await?;
            let (a, b) = (base::id::issue(), base::id::issue());
            for round in 0_u32..3_u32 {
                let mut link = pool.acquire().await?;
                let mut written = Walled::batch(&mut link, a).await?;
                holds(&format!("round {round}, the write of a"), &mut written, a).await?;
                written.commit().await?;
                drop(link);
                let mut read = Walled::snapshot(&pool, b).await?;
                holds(&format!("round {round}, the read of b"), &mut read, b).await?;
                read.rollback().await?;
            }
            names_none("after both", &pool).await
        })
    }
}
