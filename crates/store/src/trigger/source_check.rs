//! Builds the triggers table's check of its source.

use crate::trigger::names::Column;
use sea_query::{Cond, Expr, ExprTrait, SimpleExpr};
use trigger::source::SourceCase;

impl Column {
    /// The triggers table's check of a source case: the columns its case holds (`held`) are held and the others absent.
    fn shape(case: &SourceCase) -> SimpleExpr {
        let held = Self::held(case);
        SimpleExpr::from(Self::source().iter().fold(Cond::all(), |all, (column, _kind)| {
            all.add(if held.contains(column) { Expr::col(column.clone()).is_not_null() } else { Expr::col(column.clone()).is_null() })
        }))
    }

    /// The check that a row holds exactly one case's shape: every case by its number (`from_number`, the one table of the
    /// cases), from 1 until a number names none; no list of the cases is stored and no successor chain is written (ban 19).
    pub(super) fn one_shape() -> SimpleExpr {
        SimpleExpr::from((1_i64..).map(SourceCase::from_number).take_while(Result::is_ok).flatten().fold(Cond::any(), |any, case| any.add(Self::shape(&case))))
    }
}
