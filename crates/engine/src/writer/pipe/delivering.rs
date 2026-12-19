//! Sending a sheet to commit in its turn.

use super::finished::Finished;
use super::in_flight::Pipe;
use super::job::Job;
use super::ordered::Ordered;
use super::turn::Turn;
use super::waits::Waits;
use crate::refusal::Refusal;
use crate::store::Walled;
use sqlx::Postgres;
use sqlx::pool::PoolConnection;
use sqlx::postgres::PgPool;

impl Pipe {
    /// Send a sheet and commit it in its turn: every batch runs in a transaction of its own, held to the sheet's wall, that commits
    /// when every batch before it has. A statement alone runs in one too, since the wall's setting lasts only within a transaction.
    pub(super) async fn delivered(pool: &PgPool, link: &mut Option<PoolConnection<Postgres>>, job: &Job) -> Result<Finished, Refusal> {
        let statements = job.sheet.joined()?;
        // Ids begin at `FIRST` and rise by one, so the batch before this one is one less; an id of 0 is no batch the pipe sent.
        let earlier = job.id.checked_sub(1).ok_or(Refusal::WriterCrashed)?;
        let waited = match job.after {
            Waits::For(after) => job.order.until(job.id, after).await?,
            Waits::Nothing => Turn::Mine,
        };
        match (waited, job.order.turn_now(job.id)) {
            (Turn::Dropped, Turn::Mine | Turn::Dropped) | (Turn::Mine, Turn::Dropped) => return Ok(Finished::Dropped),
            (Turn::Mine, Turn::Mine) => {}
        }
        if statements.is_empty() {
            match job.order.until(job.id, earlier).await? {
                Turn::Dropped => return Ok(Finished::Dropped),
                Turn::Mine => {}
            }
            job.order.commit(job.id);
            return Ok(Finished::Committed);
        }
        let mut transaction = Walled::batch(Self::held(pool, link).await?, job.sheet.wall()).await?;
        for statement in statements {
            statement.run(&mut transaction).await?;
        }
        Self::committed(job, transaction, earlier).await
    }

    /// Commit `transaction` once every batch before the job has, or roll it back when one has failed.
    async fn committed(job: &Job, transaction: Walled<'_>, earlier: u64) -> Result<Finished, Refusal> {
        match job.order.until(job.id, earlier).await? {
            Turn::Mine => {
                transaction.commit().await?;
                job.order.commit(job.id);
                Ok(Finished::Committed)
            }
            Turn::Dropped => {
                transaction.rollback().await?;
                Ok(Finished::Dropped)
            }
        }
    }
}
