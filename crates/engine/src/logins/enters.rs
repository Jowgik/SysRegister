//! Whether a password enters the server.

use super::reaching::{MAINTENANCE, own};
use crate::refusal::Refusal;
use base::id::Uuid;
use sqlx::Connection;
use sqlx::postgres::PgConnection;
use zeroize::Zeroizing;

/// Whether `password` enters the server at `server` by `product`'s login.
///
/// # Errors
/// The server's refusal for another cause than the password, typed.
pub async fn enters(server: &str, product: Uuid, password: &Zeroizing<[u8; 32]>) -> Result<bool, Refusal> {
    let login = own(server, product, password)?.database(MAINTENANCE);
    match PgConnection::connect_with(&login).await.map_err(Refusal::from) {
        Ok(entered) => {
            entered.close().await?;
            Ok(true)
        }
        // `invalid_password`: the login is there and the password is not its own, or there is no such login.
        Err(Refusal::DatabaseOther(state)) if &state.characters() == b"28P01" => Ok(false),
        Err(refused) => Err(refused),
    }
}
