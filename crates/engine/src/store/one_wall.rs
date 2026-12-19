//! Holding a select to the rows of one wall.

use super::prepared::Prepared;
use super::selected::Selected;
use crate::refusal::Refusal;
use base::id::Uuid;
use sea_query::{DynIden, Expr, ExprTrait, PostgresQueryBuilder};
use store::stored::{Cell, RowColumn, Stored};

impl Selected {
    /// This select held to the rows of `wall` in the table of `S`: the engine adds the predicate itself, so no caller's
    /// statement reads another wall's rows (core-rules.md, bars 6 and 8).
    pub(crate) fn of_wall<S: Stored>(&self, wall: Uuid) -> Result<Self, Refusal> {
        self.in_wall(Prepared::table_of::<S>()?, wall)
    }

    /// This select held to the rows of `wall` in `table`.
    pub(crate) fn in_wall(&self, table: DynIden, wall: Uuid) -> Result<Self, Refusal> {
        let mut statement = self.statement.clone();
        let _held = statement.and_where(Expr::col((table, RowColumn::Wall)).eq(Cell::Id(wall).value()));
        let (sql, values) = statement.build(PostgresQueryBuilder);
        Ok(Self { prepared: Prepared::of(sql, values.0)?, statement })
    }
}
