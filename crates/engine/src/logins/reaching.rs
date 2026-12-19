//! How a login reaches the server.

use super::role::role;
use super::typed::typed;
use crate::refusal::Refusal;
use base::id::Uuid;
use sqlx::Connection;
use sqlx::postgres::{PgConnectOptions, PgConnection};
use std::str::FromStr;
use zeroize::Zeroizing;

/// The database the host's login is connected to while it sends these statements: the server's own, which holds no product's rows.
pub(super) const MAINTENANCE: &str = "postgres";

/// The host's login connected to the server at `server`, `postgres://user:password@host:port` without a database.
///
/// # Errors
/// The database library's refusal, typed.
pub async fn open(server: &str) -> Result<PgConnection, Refusal> {
    Ok(PgConnection::connect_with(&PgConnectOptions::from_str(server)?.database(MAINTENANCE)).await?)
}

/// How `product`'s own login reaches the server at `server`, with no database named.
///
/// # Errors
/// The database library's refusal of an address that is no Postgres's, typed.
pub fn own(server: &str, product: Uuid, password: &Zeroizing<[u8; 32]>) -> Result<PgConnectOptions, Refusal> {
    Ok(PgConnectOptions::from_str(server)?.username(&role(product)).password(&typed(password)))
}
