//! The task that reads the database's time.

use super::reading::Reading;
use super::shared::Time;
use crate::refusal::Refusal;
use crate::store::database_time;
use base::limits::{WALL_TIME_IDLE_WAIT, WALL_TIME_LINGER};
use sqlx::Postgres;
use sqlx::pool::PoolConnection;
use sqlx::postgres::PgPool;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::{Notify, watch};

impl Time {
    /// The reading task of a wall on `pool`; it ends when every handle is dropped.
    pub(in crate::writer) fn start(pool: PgPool) -> Self {
        let asked = Arc::new(AtomicU64::new(0));
        let wake = Arc::new(Notify::new());
        let (publish, latest) = watch::channel(Reading::Unread);
        let task = Arc::new(tokio::spawn(Self::work(pool, Arc::clone(&asked), Arc::clone(&wake), publish)));
        Self { task, asked, wake, latest }
    }

    async fn work(pool: PgPool, asked: Arc<AtomicU64>, wake: Arc<Notify>, publish: watch::Sender<Reading>) {
        let mut link: Option<PoolConnection<Postgres>> = None;
        let mut done: u64 = 0;
        loop {
            if asked.load(Ordering::SeqCst) <= done {
                let waited = if link.is_some() { WALL_TIME_LINGER } else { WALL_TIME_IDLE_WAIT };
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
