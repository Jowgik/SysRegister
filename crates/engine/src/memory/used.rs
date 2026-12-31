//! Reads the trigger ids the wall used from the stored rows.

use super::stored_acts::ActsRead;
use super::whole::Memory;
use crate::acts::{Asked, Recorded, Used};
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::refusal_units::{RefusalUnitColumn, RefusalUnitRow};
use crate::repeat::{RepeatColumn, RepeatRow};
use crate::store::{Prepared, Work};
use base::id::Uuid;
use base::mark::Read;
use record::state::VersionRow;
use sea_query::Query;
use std::collections::{BTreeMap, BTreeSet};
use store::stored::Stored;
use store::wall;
use trigger::claim::Claim;

impl Memory {
    /// Every trigger id and custom key the wall used, as the record holds them: each trigger an act began and each repeat's,
    /// with the outcome it recorded, what a retry of its ask is answered with (docs/design.md, section 8: "Decisions read
    /// memory, never the database."). An act's outcome is its transaction's header, through the action the trigger started,
    /// with the versions the transaction made and the units its refusal names (`Outcome::recorded`); a repeat's is its row with the first refusal's cause. An outcome
    /// is held only from rows the audit vouches for: a trigger whose action or transaction is not read, or whose act is among
    /// `failing`, is used and holds no outcome (`Recorded::Unvouched`).
    pub(super) async fn used_of(work: &mut Work, acts: &ActsRead, actions: &[action::Row<Read>], made: &[VersionRow<Read>], failing: &BTreeSet<Uuid>) -> Result<Used, Refusal> {
        let repeats = Prepared::select(&Query::select().columns(<RepeatRow>::columns()).from(RepeatColumn::Table).and_where(wall::holds(work.wall(), RepeatColumn::Wall)).to_owned())?;
        let repeats: Vec<RepeatRow<Read>> = work.select(repeats).await?;
        let units: Vec<RefusalUnitRow<Read>> = work.select(Prepared::of_wall::<RefusalUnitRow<Read>>(RefusalUnitColumn::Wall, work.wall())?).await?;
        let mut units_of = RefusalUnitRow::by_refusal(units);
        let started:BTreeMap<Uuid, Uuid> = actions.iter().map(|row| (row.trigger(), row.transaction())).collect();
        let mut made_by: BTreeMap<Uuid, Vec<VersionRow<Read>>> = BTreeMap::new();
        for row in made {
            match made_by.entry(row.tx()) {
                std::collections::btree_map::Entry::Occupied(mut held) => held.get_mut().push(row.clone()),
                std::collections::btree_map::Entry::Vacant(slot) => {
                    let _first = slot.insert(vec![row.clone()]);
                }
            }
        }
        let vouched = |tx: Uuid| acts.headers.get(&tx).filter(|_header| !failing.contains(&tx));
        // What a repeat's trigger signed, and the transaction its ask names, are read from its stored command, the one copy of them.
        let mut signed = Vec::with_capacity(repeats.len());
        for row in &repeats {
            let command = row.sent()?;
            signed.push((row, command.signed()?, command.transaction().ok_or(Refusal::RowNotFound)?));
        }
        let mut spent: Vec<Spent<'_>> = Vec::new();
        for row in &acts.triggers {
            let claim = row.claim();
            let recorded = match started.get(&claim.id()).and_then(|tx| vouched(*tx)) {
                Some(header) => {
                    let versions: Vec<VersionRow<Read>> = made_by.get(&header.id()).into_iter().flatten().cloned().collect();
                    let units: Vec<RefusalUnitRow<Read>> = units_of.remove(&header.id()).into_iter().flatten().collect();
                    Recorded::Answered { outcome: Outcome::recorded(header, &versions, &units), transaction: header.id() }
                }
                None => Recorded::Unvouched,
            };
            spent.push(Spent { trigger: claim.id(), claim, recorded, time: row.time() });
        }
        for (row, received, transaction) in &signed {
            let recorded = match (vouched(row.first()).map(transaction::Header::outcome), acts.repeat_histories.get(&row.trigger())) {
                (Some(transaction::outcome::Outcome::<crate::cause::Cause>::Refused(cause)), Some(history)) => {
                    Recorded::Answered { outcome: Outcome::repeated(row, cause, history.clone()), transaction: *transaction }
                }
                (Some(transaction::outcome::Outcome::<crate::cause::Cause>::Refused(_) | transaction::outcome::Outcome::<crate::cause::Cause>::Applied) | None, _) => Recorded::Unvouched,
            };
            spent.push(Spent { trigger: row.trigger(), claim: received.claim(), recorded, time: row.time() });
        }
        // The first ask under a key comes before the JG413 refusals of other asks under it, and earliest time first, acts and repeats
        // alike, so the operation record's first ask and state are the ones the writer held whatever order the store gave the rows.
        spent.sort_by_key(|each| (each.recorded.secondary(), each.time, each.trigger));
        let mut used = Used::none();
        for Spent { trigger, claim, recorded, time } in spent {
            used.spend(trigger, claim.origin(), claim.custom(), Asked::new(claim.payload(), claim.agent(), claim.action()), recorded, time)?;
        }
        Ok(used)
    }
}

/// One trigger id the wall used, as its row holds it: an act's trigger or a repeat's.
#[derive(Debug)]
pub struct Spent<'row> {
    trigger: Uuid,
    claim: &'row Claim,
    recorded: Recorded,
    time: i64,
}
