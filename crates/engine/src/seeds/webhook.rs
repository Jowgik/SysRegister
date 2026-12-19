//! The seeds of a product's webhook keys, kept in the secrets database (ADR 0014; ADR 0005: a webhook key is an Ed25519 signing key
//! of Jowgik, one per endpoint): one row for each key, by the key's id, naming the product it is of, so a key is read only for its own
//! product.

use super::super::refusal::Refusal;
use crate::store::Prepared;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Expr, ExprTrait, Iden, Query};
use sqlx::Row;
use sqlx::postgres::PgPool;
use store::stored::Cell;
use zeroize::Zeroizing;

/// The webhook seeds table and its columns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebhookColumn {
    /// The table itself.
    Table,
    /// The webhook key's id, the endpoint line's `signing_key_id`: one row for each key.
    Key,
    /// The product the key is of.
    Product,
    /// The key's 32-byte seed.
    Seed,
}

impl Iden for WebhookColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => store::table::Unsealed::WebhookSeeds.name(),
            Self::Key => "key",
            Self::Product => "product",
            Self::Seed => "seed",
        }
    }
}

/// Keep `seed` in `secrets` as the seed of the webhook key `key` of `product`, once.
///
/// # Errors
/// `UniqueViolation` for a key whose seed is kept already, for this product or another; the database library's refusal, typed.
pub async fn keep_webhook(secrets: &PgPool, product: Uuid, key: Uuid, seed: &Zeroizing<[u8; 32]>) -> Result<(), Refusal> {
    let mut insert = Query::insert();
    let _row = insert
        .into_table(WebhookColumn::Table)
        .columns([WebhookColumn::Key, WebhookColumn::Product, WebhookColumn::Seed])
        .values([Expr::val(Cell::Id(key).value()), Expr::val(Cell::Id(product).value()), Expr::val(Cell::Leaf(**seed).value())])
        .map_err(|_mismatch| UnitRefusal::StatementMismatch)?;
    let _sent = Prepared::insert(&insert)?.bound().execute(secrets).await?;
    Ok(())
}

/// The seed `secrets` keeps for the webhook key `key` of `product`, or none when none is kept for that key of that product: a key of
/// another product is never read for this one.
///
/// # Errors
/// `LeafNotThirtyTwoBytes` for a stored seed of another length; the database library's refusal, typed.
pub async fn kept_webhook(secrets: &PgPool, product: Uuid, key: Uuid) -> Result<Option<Zeroizing<[u8; 32]>>, Refusal> {
    let select = Query::select()
        .column(WebhookColumn::Seed)
        .from(WebhookColumn::Table)
        .and_where(Expr::col(WebhookColumn::Key).eq(Expr::val(Cell::Id(key).value())))
        .and_where(Expr::col(WebhookColumn::Product).eq(Expr::val(Cell::Id(product).value())))
        .to_owned();
    let Some(row) = Prepared::select(&select)?.bound().fetch_optional(secrets).await? else {
        return Ok(None);
    };
    let bytes = Zeroizing::new(row.try_get::<Vec<u8>, usize>(0)?);
    Ok(Some(Zeroizing::new(<[u8; 32]>::try_from(bytes.as_slice()).map_err(|_not_32| UnitRefusal::LeafNotThirtyTwoBytes)?)))
}
