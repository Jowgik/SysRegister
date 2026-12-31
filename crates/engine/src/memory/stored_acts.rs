//! Reads the wall's acts from the stored rows.

use super::refusals::Refusals;
use super::whole::Memory;
use crate::cause::Cause;
use crate::refusal::Refusal;
use crate::refusal_history::RefusalHistory;
use crate::repeat::{RepeatColumn, RepeatRow};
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

/// The acts of the wall as `Memory::load` reads them: each agent's refusals since its last applied act, the history of each
/// repeated refusal by its repeat's trigger, the wall's triggers and every transaction's header, by id.
#[derive(Debug)]
pub struct ActsRead {
    pub(super) refusals: Refusals,
    pub(super) repeat_histories: BTreeMap<Uuid, RefusalHistory>,
    pub(super) triggers: Vec<trigger::Row<'static, Read>>,
    pub(super) headers: BTreeMap<Uuid, Header<Cause, Read>>,
    pub(super) by_tx: BTreeMap<Uuid, Uuid>,
    /// The transactions of the applied acts whose rows are not held out, each with its recorded time, in the wall's sequence.
    pub(super) applied: Vec<(Uuid, i64)>,
}

impl Memory {
    /// Each agent's refusals since its last applied act, as the record holds them: the acts and repeats read in the order of
    /// their blocks, an applied act clearing its agent's, each repeat a recorded attempt added to the history its first refusal
    /// opened, and an act of `failing` is not read (its rows are held out). Given back with them are the wall's transactions'
    /// headers and its triggers, read after the blocks and the transactions so that every act a block names has its trigger
    /// among them while another engine commits.
    pub(super) async fn refusing(work: &mut Work, failing: &BTreeSet<Uuid>, atoms: &mut BTreeSet<Member>) -> Result<ActsRead, Refusal> {
        let wall = work.wall();
        let blocks = Prepared::select(
            &Query::select().columns(BlockRow::<Read>::columns()).from(BlockColumn::Table).and_where(wall::holds(wall, BlockColumn::Wall)).order_by(BlockColumn::Sequence, Order::Asc).to_owned(),
        )?;
        let headers = Prepared::select(&Query::select().columns(Header::<Cause, Read>::columns()).from(TransactionColumn::Table).and_where(wall::holds(wall, TransactionColumn::Wall)).to_owned())?;
        let triggers = Prepared::select(&Query::select().columns(<::trigger::Row<'_> as Stored>::columns()).from(TriggerColumn::Table).and_where(wall::holds(wall, TriggerColumn::Wall)).to_owned())?;
        let acts = Prepared::select(&Query::select().columns(action::node::Row::<Cause, Read>::columns()).from(ActNodeColumn::Table).and_where(wall::holds(wall, ActNodeColumn::Wall)).to_owned())?;
        let repeats = Prepared::select(&Query::select().columns(<RepeatRow<Read>>::columns()).from(RepeatColumn::Table).and_where(wall::holds(wall, RepeatColumn::Wall)).to_owned())?;
        let blocks: Vec<BlockRow<Read>> = work.select(blocks).await?;
        let headers: BTreeMap<Uuid, Header<Cause, Read>> = work.select::<Header<Cause, Read>>(headers).await?.into_iter().map(|header| (header.id(), header)).collect();
        let triggers: Vec<trigger::Row<'static, Read>> = work.select(triggers).await?;
        let agents: BTreeMap<Uuid, Uuid> = triggers.iter().map(|row| (row.id(), row.claim().agent())).collect();
        atoms.extend(triggers.iter().map(|row| Member::Trigger(row.id())));
        atoms.extend(headers.keys().map(|id| Member::Transaction(*id)));
        let called: BTreeMap<Uuid, Called<Cause>> = work.select::<action::node::Row<Cause, Read>>(acts).await?.into_iter().map(|row| (row.transaction(), row.called())).collect();
        let repeats: BTreeMap<Uuid, RepeatRow<Read>> = work.select::<RepeatRow<Read>>(repeats).await?.into_iter().map(|row| (row.trigger(), row)).collect();
        let mut last = Refusals::none();
        let mut repeat_histories: BTreeMap<Uuid, RefusalHistory> = BTreeMap::new();
        let mut applied: Vec<(Uuid, i64)> = Vec::new();
        for block in blocks {
            match block.sealed() {
                Sealed::Act(tx) => {
                    if failing.contains(&tx) {
                        continue;
                    }
                    let header = headers.get(&tx).ok_or(Refusal::ActWithoutAction)?;
                    let agent = *agents.get(&header.trigger()).ok_or(Refusal::ActWithoutAction)?;
                    match header.outcome() {
                        transaction::outcome::Outcome::<Cause>::Applied => {
                            last.clear(agent);
                            applied.push((tx, header.time()));
                        }
                        transaction::outcome::Outcome::<Cause>::Refused(cause) => {
                            let operation = called.get(&tx).ok_or(Refusal::ActWithoutAction)?.clone();
                            let _first = last.first(agent, operation, cause, tx, header.time());
                        }
                    }
                }
                // A repeat is one recorded attempt of its agent's refusal, never an act: the history keeps its count, first and
                // last time, actor and the first refusal's transaction. Its actor is read from its stored command, the one copy
                // of its trigger's claim; a repeat whose first refusal is held out is not read.
                Sealed::Repeat(trigger) => {
                    let Some(row) = repeats.get(&trigger) else {
                        continue;
                    };
                    if failing.contains(&row.first()) || failing.contains(&trigger) {
                        continue;
                    }
                    let (Some(header), Some(operation)) = (headers.get(&row.first()), called.get(&row.first()).cloned()) else {
                        continue;
                    };
                    let transaction::outcome::Outcome::<Cause>::Refused(cause) = header.outcome() else {
                        continue;
                    };
                    let agent = row.sent()?.signed()?.claim().agent();
                    if let Some(history) = last.repeated(agent, &operation, &cause, row.time())? {
                        let _was = repeat_histories.insert(trigger, history);
                    }
                }
            }
        }
        // The agent of each transaction, read through its trigger and never copied onto it: the one home of "who did it".
        // A header whose trigger the store does not hold is refused, never left out of who did what.
        let by_tx: BTreeMap<Uuid, Uuid> = headers.iter().map(|(tx, header)| agents.get(&header.trigger()).map(|agent| (*tx, *agent)).ok_or(Refusal::StoredTriggerGone)).collect::<Result<_, _>>()?;
        Ok(ActsRead { refusals: last, repeat_histories, triggers, headers, by_tx, applied })
    }
}
