//! The read of the facts a unit holds now.

use crate::refusal::Refusal;
use crate::store::Prepared;
use crate::walls::door::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use record::fact::FactRow;
use sea_query::{Expr, ExprTrait, IntoIden};
use store::declaration::fact::Lined;
use store::record::fact::FactColumn;
use store::stored::{Cell, Stored};

impl Walls {
    /// The facts `unit` holds now in the wall `by` serves: of each attribute, the one line no later line of the unit and the
    /// attribute follows, read by the statement shape the writer loads its memory by (`Lined::Facts.current`, `Memory::load`),
    /// each row read back as its own type after its tag is checked under its wall's key (design.md E4, E6). A retracted fact's
    /// line is given as stored, its stance saying so.
    ///
    /// # Errors
    /// The database library's refusal, or the record unit's refusal of a row it cannot read; `RowTagFailed` when a row's tag is
    /// not its row's; `WallKeyUnavailable` when the service holds no key for the wall.
    pub async fn current_facts(&self, by: &Writer, unit: Uuid) -> Result<Vec<FactRow<base::mark::Read>>, Refusal> {
        let wall = by.wall();
        let in_facts = Expr::col((FactColumn::Table, FactColumn::Wall)).eq(Expr::val(Cell::Id(wall).value()));
        let columns = FactRow::<base::mark::Read>::columns().into_iter().map(IntoIden::into_iden);
        self.select_open(wall, Prepared::select(&Lined::Facts.current_of(wall, unit, columns, in_facts))?).await
    }
}
