//! The connection a writer task holds.

use super::in_flight::Pipe;
use crate::refusal::Refusal;
use sqlx::Postgres;
use sqlx::pool::PoolConnection;
use sqlx::postgres::PgPool;

impl Pipe {
    /// The connection, taken if the task holds none.
    pub(super) async fn held<'a>(pool: &PgPool, link: &'a mut Option<PoolConnection<Postgres>>) -> Result<&'a mut PoolConnection<Postgres>, Refusal> {
        if link.is_none() {
            *link = Some(pool.acquire().await?);
        }
        link.as_mut().ok_or(Refusal::WriterCrashed)
    }
}
