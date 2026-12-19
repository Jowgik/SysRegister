//! The seed kept for a product's sealer.

use super::secret::Secret;
use super::secret_row::{insert, select};
use crate::refusal::Refusal;
use base::id::Uuid;
use sqlx::postgres::PgPool;
use zeroize::Zeroizing;

/// Keep `seed` in `secrets` as the seed of `product`'s sealer, once.
///
/// # Errors
/// `UniqueViolation` for a product whose seed is kept already; the database library's refusal, typed.
pub async fn keep(secrets: &PgPool, product: Uuid, seed: &Zeroizing<[u8; 32]>) -> Result<(), Refusal> {
    insert(secrets, Secret::Seed, product, seed).await
}

/// The seed `secrets` keeps for `product`'s sealer, or none when none is kept.
///
/// # Errors
/// `LeafNotThirtyTwoBytes` for a stored seed of another length; the database library's refusal, typed.
pub async fn kept(secrets: &PgPool, product: Uuid) -> Result<Option<Zeroizing<[u8; 32]>>, Refusal> {
    select(secrets, Secret::Seed, product).await
}
