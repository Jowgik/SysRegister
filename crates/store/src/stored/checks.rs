//! The checks many tables share, each written once.

use base::fact::FactType;
use sea_query::{Expr, ExprTrait, IntoColumnRef, SimpleExpr};

/// The one check of a number counted from `first`, a line, a version, a sequence or a count of leaves, as a table holds it (audit
/// S17): written once, read by every table that numbers its rows, each naming the first of its own count (`record::line::FIRST`,
/// `record::version::FIRST`, the seal's), so no table writes the 1 again.
pub fn from_first<C: IntoColumnRef>(column: C, first: i64) -> SimpleExpr {
    Expr::col(column).gte(first)
}

/// The one check of a fact type's number as a table holds it: one of the numbers of `FactType`'s own table, read from that
/// table (`FactType::from_number`) from 1 until a number names no type; no list of the types is stored (ban 19).
pub fn fact_type_known<C: IntoColumnRef>(column: C) -> SimpleExpr {
    Expr::col(column).is_in((1_i64..).take_while(|number| FactType::from_number(*number).is_ok()))
}
