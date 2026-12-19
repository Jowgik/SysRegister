//! Rebuilds the wall's kinds from its stored acts.

use super::whole::Memory;
use crate::kind_rules::carried::Carried;
use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::row::Declaration;
use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use action::fact::Row as ActionFactRow;
use base::mark::Read;
use sea_query::Query;
use store::action::fact::Column as ActFactColumn;
use store::stored::Stored;
use store::wall;

impl Memory {
    /// The kinds of the wall as the versions its sealed acts carry rebuild them: the one read of the action facts, at load. The
    /// six facts of each action that states them are read from the action facts table, which the seal covers; no table of the
    /// engine holds a kind.
    pub(super) async fn kinds_of(work: &mut Work) -> Result<WallKinds, Refusal> {
        let wall = work.wall();
        let carried = Prepared::select(&Query::select().columns(ActionFactRow::<'static, Read>::columns()).from(ActFactColumn::Table).and_where(wall::holds(wall, ActFactColumn::Wall)).to_owned())?;
        let facts: Vec<ActionFactRow<'static, Read>> = work.select(carried).await?;
        // Each action's carried facts, in the order read: `Carried::versions` keys them and `Carried::stored` refuses one stated twice.
        let rows: Vec<Declaration<Read>> = Carried::versions(wall, &facts)?;
        Ok(WallKinds::restored(wall, &rows)?)
    }
}
