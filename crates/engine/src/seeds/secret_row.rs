//! The stored row of a product's secret.

use super::secret::Secret;
use super::secret_column::SecretColumn;
use crate::refusal::Refusal;
use crate::store::Prepared;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Expr, ExprTrait, Query};
use sqlx::Row;
use sqlx::postgres::PgPool;
use store::stored::Cell;
use zeroize::Zeroizing;

/// Keep `bytes` in `secrets` as the `secret` of `product`, once.
///
/// # Errors
/// `UniqueViolation` for a product that has one already; `RowNotFound` when the database answers that it wrote no row; the database
/// library's refusal, typed.
pub(crate) async fn insert(secrets: &PgPool, secret: Secret, product: Uuid, bytes: &Zeroizing<[u8; 32]>) -> Result<(), Refusal> {
    let mut insert = Query::insert();
    let _row = insert
        .into_table(SecretColumn::Table(secret.clone()))
        .columns([SecretColumn::Product, SecretColumn::Bytes(secret)])
        .values([Expr::val(Cell::Id(product).value()), Expr::val(Cell::Leaf(**bytes).value())])
        .map_err(|_mismatch| UnitRefusal::StatementMismatch)?;
    Prepared::insert(&insert)?.one_written(secrets).await
}

/// The `secret` that `secrets` keeps for `product`, or none.
///
/// # Errors
/// `LeafNotThirtyTwoBytes` for a stored secret of another length; the database library's refusal, typed.
pub(crate) async fn select(secrets: &PgPool, secret: Secret, product: Uuid) -> Result<Option<Zeroizing<[u8; 32]>>, Refusal> {
    let select = Query::select()
        .column(SecretColumn::Bytes(secret.clone()))
        .from(SecretColumn::Table(secret))
        .and_where(Expr::col(SecretColumn::Product).eq(Expr::val(Cell::Id(product).value())))
        .to_owned();
    let Some(row) = Prepared::select(&select)?.bound().fetch_optional(secrets).await? else {
        return Ok(None);
    };
    let bytes = Zeroizing::new(row.try_get::<Vec<u8>, usize>(0)?);
    Ok(Some(Zeroizing::new(<[u8; 32]>::try_from(bytes.as_slice()).map_err(|_not_32| UnitRefusal::LeafNotThirtyTwoBytes)?)))
}
