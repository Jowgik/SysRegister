//! Rebuilds the wall's kinds from its stored acts.

use super::whole::Memory;
use crate::kind_rules::carried::Carried;
use crate::kind_rules::ending::KindEnd;
use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::row::Declaration;
use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use action::fact::Row as ActionFactRow;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read;
use sea_query::Query;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use store::action::fact::Column as ActFactColumn;
use store::stored::Stored;
use store::wall;

impl Memory {
    /// The kinds of the wall as its sealed acts rebuild them: the versions they carry, and then each step of a kind's end in the wall's
    /// sequence, at the time its act recorded. The one read of the action facts, at load, from the action facts table, which the seal
    /// covers; no table of the engine holds a kind or its end. `applied` is the wall's applied acts in that sequence, an act the audit
    /// holds out not among them, so a step held out is not read and ends nothing while it is held.
    pub(super) async fn kinds_of(work: &mut Work, applied: &[(Uuid, i64)], actions: &[action::Row<Read>]) -> Result<WallKinds, Refusal> {
        let wall = work.wall();
        let carried = Prepared::select(&Query::select().columns(ActionFactRow::<'static, Read>::columns()).from(ActFactColumn::Table).and_where(wall::holds(wall, ActFactColumn::Wall)).to_owned())?;
        let facts: Vec<ActionFactRow<'static, Read>> = work.select(carried).await?;
        // Each action's carried facts, in the order read: `Carried::versions` keys them and `Carried::stored` refuses one stated twice.
        let rows: Vec<Declaration<Read>> = Carried::versions(wall, &facts)?;
        let mut kinds = WallKinds::restored(wall, &rows)?;
        // The facts of each action that takes a step of a kind's end, by its transaction, in the order read.
        let transactions: BTreeMap<Uuid, Uuid> = actions.iter().map(|action| (action.id(), action.transaction())).collect();
        let mut stated: BTreeMap<Uuid, Vec<(Uuid, &FactValue)>> = BTreeMap::new();
        for row in facts.iter().filter(|row| KindEnd::owns(row.fact().attribute())) {
            let transaction = *transactions.get(&row.action()).ok_or(Refusal::ActWithoutAction)?;
            let held = match stated.entry(transaction) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(first) => first.insert(Vec::new()),
            };
            held.push((row.fact().attribute(), row.fact().value()));
        }
        for (transaction, time) in applied {
            if let Some(held) = stated.get(transaction) {
                kinds = kinds.ended(&KindEnd::stored(held.iter().copied())?, *time)?;
            }
        }
        Ok(kinds)
    }
}
