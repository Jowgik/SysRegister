//! Giving a product's database to its login.

use super::Statement;
use super::closed::Closed;
use super::database::Database;
use super::sent::sent;
use crate::refusal::Refusal;
use base::id::Uuid;
use sqlx::postgres::PgConnection;

/// `database` of `product` closed to every other login, then given to the product's: in that order, so no other login enters it once it
/// is the product's. Both again change nothing.
///
/// # Errors
/// The server's refusal, typed.
pub async fn hand(host: &mut PgConnection, product: Uuid, database: Database) -> Result<(), Refusal> {
    sent(host, Statement::Close { closed: Closed::Product { product, database: database.clone() } }).await?;
    sent(host, Statement::Own { product, database }).await
}
