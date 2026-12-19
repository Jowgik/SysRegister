//! Builds the statement of a read.

use super::table::{Condition, Read, Test};
use sea_query::{Asterisk, Expr, ExprTrait, Func, Query, SelectStatement};
use store::stored::{Cell, Stored};

impl<S: Stored> Read<S> {
    /// The select of the columns of `S` over the table of `S` with the conditions, without the wall's predicate.
    pub(crate) fn rows(&self) -> SelectStatement {
        let mut statement = Query::select();
        let _columns = statement.columns(S::columns()).from(self.table.clone());
        self.held(&mut statement);
        statement
    }

    /// The select of how many rows meet the conditions, without the wall's predicate.
    pub(crate) fn counted(&self) -> SelectStatement {
        let mut statement = Query::select();
        let _counted = statement.expr(Func::count(Expr::col(Asterisk))).from(self.table.clone());
        self.held(&mut statement);
        statement
    }

    fn held(&self, statement: &mut SelectStatement) {
        for Condition { column, test } in &self.conditions {
            let held = Expr::col(column.clone());
            let _added = statement.and_where(match test {
                Test::Equals(value) => held.eq(value.clone().value()),
                Test::Below(value) => held.lt(value.clone().value()),
                Test::Above(value) => held.gt(value.clone().value()),
                Test::AtMost(value) => held.lte(value.clone().value()),
                Test::Among(values) => held.is_in(values.iter().cloned().map(Cell::value)),
                Test::Absent => held.is_null(),
                Test::Present => held.is_not_null(),
            });
        }
    }
}
