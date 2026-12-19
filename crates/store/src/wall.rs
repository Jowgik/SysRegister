//! Wall (founder-rulings.md#identity-agent-permission, rule 14: "the wall is the org"; founder-rulings.md#atoms-and-units, 2026-11-12, "agreed with the
//! recommendation."): the one record, closed to every other, that a unit belongs to. Every unit carries exactly one wall,
//! held as the plain private `Uuid` of the wall's id; one writer applies a wall's changes (founder-rulings.md#transaction).
//! A wall is one plain value, so its one rule lives here as a function and not in a single-field type (ban 17).

use base::id::Uuid;
use crate::stored::Cell;
use sea_query::{Expr, ExprTrait, IntoColumnRef, SimpleExpr};

/// The condition that a row is `wall`'s, by the column that names its wall: the one home of it, for every select of every unit
/// and of the engine.
#[must_use]
pub fn holds<R: IntoColumnRef>(wall: Uuid, column: R) -> SimpleExpr {
    Expr::col(column).eq(Expr::val(Cell::Id(wall).value()))
}
