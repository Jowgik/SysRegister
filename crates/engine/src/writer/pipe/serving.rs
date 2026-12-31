//! The writer task of one connection.

use super::done::Done;
use super::finished::Finished;
use super::in_flight::Pipe;
use super::job::Job;
use super::ordered::Ordered;
use base::limits::WALL_WRITER_LINGER;
use sqlx::Postgres;
use sqlx::pool::PoolConnection;
use sqlx::postgres::PgPool;
use tokio::sync::mpsc;

impl Pipe {
    /// The writer task of one connection.
    pub(super) async fn work(writer: usize, pool: PgPool, mut inbox: mpsc::Receiver<Job>, reports: mpsc::Sender<Done>) {
        let mut link: Option<PoolConnection<Postgres>> = None;
        loop {
            let ask = if link.is_some() {
                match tokio::time::timeout(WALL_WRITER_LINGER, inbox.recv()).await {
                    Ok(next) => next,
                    Err(_elapsed) => {
                        link = None;
                        continue;
                    }
                }
            } else {
                inbox.recv().await
            };
            let Some(job) = ask else {
                return;
            };
            let id = job.id;
            let finished = match Self::delivered(&pool, &mut link, &job).await {
                Ok(finished) => finished,
                Err(failure) => {
                    job.order.fail(id);
                    link = None;
                    Finished::Failed(failure)
                }
            };
            match finished {
                Finished::Dropped => link = None,
                Finished::Committed | Finished::Failed(_) => {}
            }
            match reports.send(Done { writer, id, finished }).await {
                Ok(()) => {}
                // The decider is gone: no batch is sent to this task again.
                Err(_closed) => return,
            }
        }
    }
}
