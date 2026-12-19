//! Making a product's login.

use super::Statement;
use super::made::Made;
use super::sent::sent;
use super::verifier::Verifier;
use crate::refusal::Refusal;
use base::id::Uuid;
use sqlx::postgres::PgConnection;
use zeroize::Zeroizing;

/// The login of `product` made, with `password`.
///
/// # Errors
/// The server's refusal, typed; a login that is there already is `Made::There` and no refusal.
pub async fn create(host: &mut PgConnection, product: Uuid, password: &Zeroizing<[u8; 32]>) -> Result<Made, Refusal> {
    let verifier = Verifier::of(product, password)?;
    match sent(host, Statement::Create { product, verifier }).await {
        Ok(()) => Ok(Made::New),
        // `duplicate_object`: a login by the product's name is there already.
        Err(Refusal::DatabaseOther(state)) if &state.characters() == b"42710" => Ok(Made::There),
        Err(refused) => Err(refused),
    }
}
