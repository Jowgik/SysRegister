//! Reads the fact rows an erasure names.

use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use base::id::Uuid;
use base::mark::Read;
use record::fact::FactRow;
use sea_query::{Expr, ExprTrait, Query};
use store::record::fact::FactColumn;
use store::stored::{Cell, Stored};
use store::wall;

impl super::applying::Applying {
    /// The fact rows of `erasure`'s unit and facts in the wall.
    ///
    /// # Errors
    /// The database's refusal; `RowTagFailed`.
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
