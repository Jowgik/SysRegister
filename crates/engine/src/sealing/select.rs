//! The select of the rows of one table that carry one of some keys.

use crate::refusal::Refusal;
use crate::store::{Prepared, Selected};
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Expr, ExprTrait, Query};
use store::stored::{Cell, Stored};
use store::wall;

/// The select of the rows of `S` in `wall` whose `key_column` is one of `keys`.
pub(super) fn among<S: Stored>(wall: Uuid, wall_column: S::Column, key_column: S::Column, keys: &[Uuid]) -> Result<Selected, Refusal> {
    let table = S::table().get_table_name().cloned().ok_or(UnitRefusal::StatementNoTable)?;
    Prepared::select(
        &Query::select()
            .columns(S::columns())
            .from(table)
            .and_where(wall::holds(wall, wall_column))
            .and_where(Expr::col(key_column).is_in(keys.iter().map(|id| Expr::val(Cell::Id(*id).value()))))
            .to_owned(),
    )
}
