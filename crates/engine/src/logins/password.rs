//! The password kept for a product's login.

use crate::refusal::Refusal;
use crate::seeds::{self, Secret};
use base::id::Uuid;
use sqlx::postgres::PgPool;
use zeroize::Zeroizing;

/// Keep `password` in `secrets` as the password of `product`'s login, once.
///
/// # Errors
/// `UniqueViolation` for a product whose password is kept already; the database library's refusal, typed.
pub async fn keep(secrets: &PgPool, product: Uuid, password: &Zeroizing<[u8; 32]>) -> Result<(), Refusal> {
    seeds::insert(secrets, Secret::Password, product, password).await
}

/// The password `secrets` keeps for `product`'s login, or none when none is kept.
///
/// # Errors
/// `LeafNotThirtyTwoBytes` for a stored password of another length; the database library's refusal, typed.
pub async fn kept(secrets: &PgPool, product: Uuid) -> Result<Option<Zeroizing<[u8; 32]>>, Refusal> {
    seeds::select(secrets, Secret::Password, product).await
}
