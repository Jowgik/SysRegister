//! Builds the transactions table's check of its outcome.

use crate::transaction::names::{Column, Constraint};
use sea_query::{Cond, Expr, ExprTrait, SimpleExpr};
use transaction::outcome::Tag;

impl Column {
    /// The table's check of the outcome columns: a row holds one case's shape, each column its case holds held and each other
    /// absent, read from `held` for every case.
    pub(super) fn outcome_check() -> (Constraint, SimpleExpr) {
        let shape = |case: &Tag| {
            let held = Self::held(case);
            Self::outcome().iter().fold(Cond::all(), |all, (column, _kind)| {
                all.add(if held.contains(column) { Expr::col(column.clone()).is_not_null() } else { Expr::col(column.clone()).is_null() })
            })
        };
        (Constraint::RefusalWithPath, SimpleExpr::from(Cond::any().add(shape(&Tag::Applied)).add(shape(&Tag::Refused))))
    }
}
