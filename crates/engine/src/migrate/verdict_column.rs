//! The step that gives the recorded migration row its verdict column.

use super::compat::Compat;
use super::recorded::Recorded;
use sea_query::{ColumnDef, Expr, ExprTrait, PostgresQueryBuilder, Query, SimpleExpr, Table};
use sqlx::migrate::Migration;

impl Compat {
    /// The step `number` that gives the recorded migration row its verdict column: it adds the nullable column and backfills
    /// each row recorded before it with the verdict its step states (`recorded`), never with a default of its own.
    #[must_use]
    pub(crate) fn column_step(number: i64, description: &'static str, recorded: impl IntoIterator<Item = (i64, Compat)>) -> Migration {
        Self::Compatible.recorded_from(number, description, Self::column_sql(recorded), number)
    }

    /// The statements of the verdict column step: the nullable column, and each recorded row backfilled with its step's verdict.
    pub(crate) fn column_sql(recorded: impl IntoIterator<Item = (i64, Compat)>) -> String {
        let mut alter = Table::alter();
        let _column = alter.table(Recorded::Table).add_column(ColumnDef::new(Recorded::Compat).text());
        let mut update = Query::update();
        let _value = update.table(Recorded::Table).value(Recorded::Compat, Self::backfill(recorded));
        let _null = update.and_where(Expr::col(Recorded::Compat).is_null());
        let mut backfill = String::new();
        let _sql = update.build_collect_any(&PostgresQueryBuilder, &mut backfill);
        format!("{}; {backfill}", alter.build(PostgresQueryBuilder))
    }

    /// The verdict of each recorded row, by its step's number: a case on the version, no arm for a number no step states.
    fn backfill(recorded: impl IntoIterator<Item = (i64, Compat)>) -> SimpleExpr {
        let mut recorded = recorded.into_iter();
        let Some((first_number, first_compat)) = recorded.next() else {
            return Expr::null();
        };
        let mut case = Expr::case(Expr::col(Recorded::Version).eq(first_number), Expr::val(first_compat.word()));
        for (number, compat) in recorded {
            case = case.case(Expr::col(Recorded::Version).eq(number), Expr::val(compat.word()));
        }
        case.into()
    }
}
