//! The walls a record founded, read from their founding acts while the record is still read whole.

use crate::migrate::Compat;
use crate::refusal::Refusal;
use crate::schema::Step;
use crate::store::selected_walls;
use action::operation::Operation;
use base::id::Uuid;
use sea_query::{Expr, ExprTrait, Query};
use sqlx::PgConnection;
use sqlx::migrate::Migrator;
use std::collections::BTreeSet;
use store::action::node::Column as ActNodeColumn;
use store::stored::Cell;

/// What the record's founding acts give of the walls it founded, read under the migrator's lock before a run (design.md principle 4: "One
/// source per fact; everything else is derived by the engine"). The founded walls table (`crate::founded`) is derived from the
/// founding acts; once the row security step is applied no read with no wall set reaches them, so the table of a database founded before
/// it is derived here, before that step, never trusted empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Foundings {
    /// The run applies no row security step: the database holds it, and the founded walls table with it, which every founding writes
    /// with its act and every start rebuilds from it; or the migrator holds no such step.
    Secured,
    /// The run applies the row security step to a database with no act nodes table: no founding act is held.
    NoActNodes,
    /// The run applies the row security step to a database whose act nodes are read whole: every wall a founding act names.
    Named(BTreeSet<Uuid>),
}

impl Foundings {
    /// What the database of `connection` holds, before `migrator` runs on it.
    ///
    /// # Errors
    /// The database library's refusal, typed; as `selected_walls` for a stored wall that is no id.
    pub(crate) async fn read(connection: &mut PgConnection, migrator: &Migrator) -> Result<Self, Refusal> {
        let recorded: BTreeSet<i64> = Compat::versions(&mut *connection).await?.into_iter().collect();
        let security = Step::RowSecurity.number();
        if recorded.contains(&security) || !migrator.version_exists(security) {
            return Ok(Self::Secured);
        }
        if !recorded.contains(&Step::ActNodes.number()) {
            return Ok(Self::NoActNodes);
        }
        let founding = Query::select()
            .distinct()
            .column(ActNodeColumn::Wall)
            .from(ActNodeColumn::Table)
            .and_where(Expr::col(ActNodeColumn::Operation).eq(Cell::Int(Operation::Found.number()).value()))
            .to_owned();
        Ok(Self::Named(selected_walls(&mut *connection, &founding).await?))
    }
}
