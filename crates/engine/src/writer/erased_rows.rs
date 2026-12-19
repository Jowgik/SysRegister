//! Reads the fact rows an erasure names.

use super::applying::Applying;
use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use base::id::Uuid;
use base::mark::Read;
use record::fact::FactRow;
use sea_query::{Expr, ExprTrait, Query};
use store::record::fact::FactColumn;
use store::stored::{Cell, Stored};
use store::wall;

impl Applying {
    /// The fact rows of `erasure`'s unit, of every fact it names, that `wall` holds. They are read through the engine's own reader, so
    /// each row's tag is checked before it is used (design.md E4): a row changed outside the engine is never destroyed as if it were
    /// the value.
    ///
    /// # Errors
    /// The database's refusal of the select; `RowTagFailed` for a row whose tag fails.
    pub(super) async fn erased_rows(work: &mut Work, wall: Uuid, erasure: &crate::keys::SensitiveErasure) -> Result<Vec<FactRow<Read>>, Refusal> {
        let select = Query::select()
            .columns(<FactRow<Read>>::columns())
            .from(FactColumn::Table)
            .and_where(wall::holds(wall, FactColumn::Wall))
            .and_where(Expr::col(FactColumn::Unit).eq(Expr::val(Cell::Id(erasure.unit()).value())))
            .and_where(Expr::col(FactColumn::Attribute).is_in(erasure.facts().iter().map(|fact| Expr::val(Cell::Id(*fact).value()))))
            .to_owned();
        work.select(Prepared::select(&select)?).await
    }
}
