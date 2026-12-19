//! Closing a database to every other login.

use super::Statement;
use super::closed::Closed;
use super::sent::sent;
use crate::refusal::Refusal;
use sqlx::Connection;
use sqlx::postgres::PgConnection;

/// The database `closed`, at `url` by the login that made it, closed to every other login: a replay's, before a row is in it, so no other
/// login reads it or holds a connection that keeps it from being taken away.
///
/// # Errors
/// The server's refusal, typed.
pub async fn close(url: &str, closed: Closed) -> Result<(), Refusal> {
    let mut owner = PgConnection::connect(url).await?;
    sent(&mut owner, Statement::Close { closed }).await?;
    Ok(owner.close().await?)
}
