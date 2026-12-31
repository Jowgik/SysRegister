//! A product's plan kept in the secrets database, one row for each product, written once at provision.

use super::super::refusal::Refusal;
use crate::store::Prepared;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Expr, ExprTrait, Iden, Query};
use sqlx::Row;
use sqlx::postgres::PgPool;
use store::stored::Cell;

/// The product plans table and its columns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanColumn {
    /// The table itself.
    Table,
    /// The product the plan is of: one row for each product.
    Product,
    /// The plan word: `free` or `paid`.
    Plan,
}

impl Iden for PlanColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => store::table::Unsealed::ProductPlans.name(),
            Self::Product => "product",
            Self::Plan => "plan",
        }
    }
}

/// Keep `plan` in `secrets` as the plan of `product`, once; a plan already kept for the product stays.
///
/// # Errors
/// `UniqueViolation` for a product that has one already; `RowNotFound` when the database answers that it wrote no row; the database
/// library's refusal, typed.
pub async fn keep_plan(secrets: &PgPool, product: Uuid, plan: &str) -> Result<(), Refusal> {
    let mut insert = Query::insert();
    let _row = insert
        .into_table(PlanColumn::Table)
        .columns([PlanColumn::Product, PlanColumn::Plan])
        .values([Expr::val(Cell::Id(product).value()), Expr::val(Cell::Text(plan.to_owned()).value())])
        .map_err(|_mismatch| UnitRefusal::StatementMismatch)?;
    Prepared::insert(&insert)?.one_written(secrets).await
}

/// The plan word `secrets` keeps for `product`, or none when no plan is kept.
///
/// # Errors
/// The database library's refusal, typed.
pub async fn kept_plan(secrets: &PgPool, product: Uuid) -> Result<Option<String>, Refusal> {
    let select = Query::select()
        .column(PlanColumn::Plan)
        .from(PlanColumn::Table)
        .and_where(Expr::col(PlanColumn::Product).eq(Expr::val(Cell::Id(product).value())))
        .to_owned();
    let Some(row) = Prepared::select(&select)?.bound().fetch_optional(secrets).await? else {
        return Ok(None);
    };
    Ok(Some(row.try_get::<String, usize>(0)?))
}
