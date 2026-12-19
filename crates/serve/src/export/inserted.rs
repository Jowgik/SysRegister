//! The inserts of a table's rows.

use base::refusal::Refusal as UnitRefusal;
use contract::refusal::Refusal;
use sea_query::{Alias, Expr, PostgresQueryBuilder, Query};

/// The rows one insert of the dump carries at most: a large wall's rows are written over as many inserts as they need, none left out.
const ROWS_AN_INSERT: usize = 500;

/// The inserts of `rows` into `table`, at most `ROWS_AN_INSERT` rows each, appended to `statements`; none for no row.
///
/// # Errors
/// `StatementMismatch` for a row whose values do not match the columns.
pub(super) fn inserted(statements: &mut Vec<String>, table: &str, columns: &[&str], rows: Vec<Vec<Expr>>) -> Result<(), Refusal> {
    let mut rows = rows.into_iter().peekable();
    while rows.peek().is_some() {
        let mut insert = Query::insert();
        let _into = insert.into_table(Alias::new(table)).columns(columns.iter().map(|column| Alias::new(*column)));
        for cells in rows.by_ref().take(ROWS_AN_INSERT) {
            let _valued = insert.values(cells).map_err(|_mismatch| UnitRefusal::StatementMismatch)?;
        }
        statements.push(insert.to_string(PostgresQueryBuilder));
    }
    Ok(())
}
