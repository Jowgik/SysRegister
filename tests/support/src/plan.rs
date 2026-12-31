//! A secrets-database plan row refused for one product, to test a provision whose last step fails.

use crate::failure::Failure;
use base::id::Uuid;
use engine::migrate::{Compat, migrator_of};
use engine::seeds::PlanColumn;
use sea_query::{Alias, ColumnDef, Expr, ExprTrait, PostgresQueryBuilder, Table};
use sqlx::migrate::Migrator;
use sqlx::postgres::PgPool;
use store::stored::Cell;

/// The secrets-database step that recorded the verdict column.
const VERDICT_STEP: i64 = 3;

/// The migration number of this product's refusal step or, with `lift`, of its lifting step.
fn number(product: Uuid, lift: bool) -> i64 {
    let bytes = product.as_bytes();
    let mut head = [0u8; 8];
    head.copy_from_slice(&bytes[..8]);
    let base = (i64::from_be_bytes(head) & 0x0fff_ffff_ffff_ffff) | 0x1000_0000_0000_0000;
    if lift { base | 0x2000_0000_0000_0000 } else { base }
}

/// The name this product's refusal gives its check column.
fn column(product: Uuid) -> String {
    format!("sreg_refuse_{}", product.simple())
}

/// The name this product's refusal gives its check constraint.
fn constraint(product: Uuid) -> String {
    format!("sreg_refuse_{}_check", product.simple())
}

/// The migrator of one test step, stated compatible.
fn step(number: i64, sql: String) -> Migrator {
    let migration = Compat::Compatible.recorded_from(number, "test plan row refusal", sql, VERDICT_STEP);
    migrator_of(vec![migration])
}

/// Refuse the insertion of a plan row for `product`, so the database write is the step that fails.
///
/// # Errors
/// The database library's refusal.
pub async fn refuse_for(secrets: &str, product: Uuid) -> Result<(), Failure> {
    let pool = PgPool::connect(secrets).await?;
    let mut guard = ColumnDef::new(Alias::new(column(product)));
    let _checked = guard.integer().check((Alias::new(constraint(product)), Expr::col(PlanColumn::Product).ne(Expr::val(Cell::Id(product).value()))));
    let mut alter = Table::alter();
    let _column = alter.table(PlanColumn::Table).add_column(guard);
    let sql = alter.build(PostgresQueryBuilder);
    step(number(product, false), sql).run(&pool).await?;
    pool.close().await;
    Ok(())
}

/// Lift the refusal of `product`'s plan row.
///
/// # Errors
/// The database library's refusal.
pub async fn allow_for(secrets: &str, product: Uuid) -> Result<(), Failure> {
    let pool = PgPool::connect(secrets).await?;
    let mut alter = Table::alter();
    let _column = alter.table(PlanColumn::Table).drop_constraint(Alias::new(constraint(product))).drop_column(Alias::new(column(product)));
    let sql = alter.build(PostgresQueryBuilder);
    step(number(product, true), sql).run(&pool).await?;
    pool.close().await;
    Ok(())
}

/// Keep a plan word that is no plan for `product`, so a kept row reads as damaged.
///
/// # Errors
/// The database library's refusal.
pub async fn damage_plan(secrets: &str, product: Uuid) -> Result<(), Failure> {
    let pool = PgPool::connect(secrets).await?;
    let kept = engine::seeds::keep_plan(&pool, product, "{ not a plan").await;
    pool.close().await;
    Ok(kept?)
}
