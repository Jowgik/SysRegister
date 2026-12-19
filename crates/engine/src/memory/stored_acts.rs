//! Reads the wall's acts from the stored rows.

use super::refusals::Refusing;
use super::whole::Memory;
use crate::cause::Cause;
use crate::refusal::Refusal;
use crate::sealing::{BlockColumn, BlockRow, Sealed};
use crate::store::{Prepared, Work};
use action::operation::Called;
use base::id::Uuid;
use base::mark::Read;
use node::member::Member;
use sea_query::{Order, Query};
use std::collections::{BTreeMap, BTreeSet};
use store::action::node::Column as ActNodeColumn;
use store::stored::Stored;
use store::transaction::Column as TransactionColumn;
use store::trigger::Column as TriggerColumn;
use store::wall;
use transaction::Header;

/// The acts of the wall as `Memory::load` reads them: each agent's refusals since its last applied act, the wall's triggers
/// and every transaction's header, by id.
#[derive(Debug)]
pub struct ActsRead {
    pub(super) refusals: BTreeMap<Uuid, BTreeMap<(Called<Cause>, Cause), Uuid>>,
    pub(super) triggers: Vec<trigger::Row<'static, Read>>,
    pub(super) headers: BTreeMap<Uuid, Header<crate::cause::Cause, Read>>,
    pub(super) by_tx: BTreeMap<Uuid, Uuid>,
}

impl Memory {
    /// Each agent's refusals since its last applied act, as the record holds them: the acts read in the order of their blocks,
    /// an applied act clearing its agent's; a repeat is no act and changes nothing of them, and an act of `failing` is not read
    /// (its rows are held out). Given back with them are the wall's transactions' headers and its triggers, read after the
    /// blocks and the transactions so that every act a block names has its trigger among them while another engine commits.
    pub(super) async fn refusing(work: &mut Work, failing: &BTreeSet<Uuid>, atoms: &mut BTreeSet<Member>) -> Result<ActsRead, Refusal> {
        let wall = work.wall();
        let blocks = Prepared::select(
            &Query::select().columns(BlockRow::<Read>::columns()).from(BlockColumn::Table).and_where(wall::holds(wall, BlockColumn::Wall)).order_by(BlockColumn::Sequence, Order::Asc).to_owned(),
        )?;
        let headers = Prepared::select(&Query::select().columns(Header::<crate::cause::Cause, Read>::columns()).from(TransactionColumn::Table).and_where(wall::holds(wall, TransactionColumn::Wall)).to_owned())?;
        let triggers = Prepared::select(&Query::select().columns(<::trigger::Row as store::stored::Stored>::columns()).from(TriggerColumn::Table).and_where(wall::holds(wall, TriggerColumn::Wall)).to_owned())?;
        let acts = Prepared::select(&Query::select().columns(action::node::Row::<crate::cause::Cause, Read>::columns()).from(ActNodeColumn::Table).and_where(wall::holds(wall, ActNodeColumn::Wall)).to_owned())?;
        let blocks: Vec<BlockRow<Read>> = work.select(blocks).await?;
        let headers: BTreeMap<Uuid, Header<crate::cause::Cause, Read>> = work.select::<Header<crate::cause::Cause, Read>>(headers).await?.into_iter().map(|header| (header.id(), header)).collect();
        let triggers: Vec<trigger::Row<'static, Read>> = work.select(triggers).await?;
        let agents: BTreeMap<Uuid, Uuid> = triggers.iter().map(|row| (row.id(), row.claim().agent())).collect();
        atoms.extend(triggers.iter().map(|row| Member::Trigger(row.id())));
        atoms.extend(headers.keys().map(|id| Member::Transaction(*id)));
        let called: BTreeMap<Uuid, Called<Cause>> = work.select::<action::node::Row<crate::cause::Cause, Read>>(acts).await?.into_iter().map(|row| (row.transaction(), row.called())).collect();
        let mut last: BTreeMap<Uuid, BTreeMap<(Called<Cause>, Cause), Uuid>> = BTreeMap::new();
        for block in blocks {
            let Sealed::Act(tx) = block.sealed() else {
                continue;
            };
            if failing.contains(&tx) {
                continue;
            }
            let header = headers.get(&tx).ok_or(Refusal::ActWithoutAction)?;
            let agent = *agents.get(&header.trigger()).ok_or(Refusal::ActWithoutAction)?;
            match header.outcome() {
                transaction::outcome::Outcome::<crate::cause::Cause>::Applied => {
                    let _cleared = last.remove(&agent);
                }
                transaction::outcome::Outcome::<crate::cause::Cause>::Refused(cause) => {
                    let operation = called.get(&tx).ok_or(Refusal::ActWithoutAction)?.clone();
                    Refusing { called: operation, cause, first: tx }.kept_in(&mut last, agent);
                }
            }
        }
        // The agent of each transaction, read through its trigger and never copied onto it: the one home of "who did it".
        // A header whose trigger the store does not hold is refused, never left out of who did what.
        let by_tx: BTreeMap<Uuid, Uuid> = headers.iter().map(|(tx, header)| agents.get(&header.trigger()).map(|agent| (*tx, *agent)).ok_or(Refusal::StoredTriggerGone)).collect::<Result<_, _>>()?;
        Ok(ActsRead { refusals: last, triggers, headers, by_tx })
    }
}
