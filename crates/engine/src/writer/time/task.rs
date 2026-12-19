//! The task that reads the database's time.

use super::reading::Reading;
use super::shared::Time;
use crate::refusal::Refusal;
use crate::store::database_time;
use sqlx::Postgres;
use sqlx::pool::PoolConnection;
use sqlx::postgres::PgPool;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::sync::{Notify, watch};

/// How long the reading task keeps its connection after its last reading before it gives it back to the pool.
const LINGER: Duration = Duration::from_millis(50);

/// How long a reading task with no connection waits for an ask before it looks whether any handle is left.
const IDLE: Duration = Duration::from_secs(1);

impl Time {
    /// The reading task of a wall on `pool`; it ends when every handle is dropped.
    pub(in crate::writer) fn start(pool: PgPool) -> Self {
        let asked = Arc::new(AtomicU64::new(0));
        let wake = Arc::new(Notify::new());
        let (publish, latest) = watch::channel(Reading::Unread);
        let _task = tokio::spawn(Self::work(pool, Arc::clone(&asked), Arc::clone(&wake), publish));
        Self { asked, wake, latest }
    }

    async fn work(pool: PgPool, asked: Arc<AtomicU64>, wake: Arc<Notify>, publish: watch::Sender<Reading>) {
        let mut link: Option<PoolConnection<Postgres>> = None;
        let mut done: u64 = 0;
        loop {
            if asked.load(Ordering::SeqCst) <= done {
                let waited = if link.is_some() { LINGER } else { IDLE };
                if tokio::time::timeout(waited, wake.notified()).await.is_err() {
                    link = None;
                }
                if publish.is_closed() {
                    return;
                }
                continue;
            }
            let covers = asked.load(Ordering::SeqCst);
            let time = Self::read(&pool, &mut link).await;
            if time.is_err() {
                link = None;
            }
            done = covers;
            let _earlier = publish.send_replace(Reading::Read { covers, time });
        }
    }

    async fn read(pool: &PgPool, link: &mut Option<PoolConnection<Postgres>>) -> Result<i64, Refusal> {
        if link.is_none() {
            *link = Some(pool.acquire().await?);
        }
        database_time(link.as_mut().ok_or(Refusal::WriterCrashed)?).await
    }
}
