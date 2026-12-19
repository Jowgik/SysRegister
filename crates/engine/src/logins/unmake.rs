//! Dropping a product's login.

use super::Statement;
use super::sent::sent;
use crate::refusal::Refusal;
use base::id::Uuid;
use sqlx::postgres::PgConnection;

/// The login of `product` dropped, once its databases are.
///
/// # Errors
/// The server's refusal, typed: it refuses a login that still owns a database.
pub async fn unmake(host: &mut PgConnection, product: Uuid) -> Result<(), Refusal> {
    sent(host, Statement::Drop { product }).await
}
