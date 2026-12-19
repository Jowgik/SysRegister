//! Reads the trigger ids the wall used from the stored rows.

use super::stored_acts::ActsRead;
use super::whole::Memory;
use crate::acts::{Asked, Recorded, Used};
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::repeat::{RepeatColumn, RepeatRow};
use crate::store::{Prepared, Work};
use base::id::Uuid;
use base::mark::Read;
use record::state::VersionRow;
use sea_query::Query;
use std::collections::{BTreeMap, BTreeSet};
use store::stored::Stored;
use store::wall;

impl Memory {
    /// Every trigger id and custom key the wall used, as the record holds them: each trigger an act began and each repeat's,
    /// with the outcome it recorded, what a retry of its ask is answered with (docs/design.md, section 8: "Decisions read
    /// memory, never the database."). An act's outcome is its transaction's header, through the action the trigger started,
    /// with the versions the transaction made (`Outcome::recorded`); a repeat's is its row with the first refusal's cause. An outcome
    /// is held only from rows the audit vouches for: a trigger whose action or transaction is not read, or whose act is among
    /// `failing`, is used and holds no outcome (`Recorded::Unvouched`).
    pub(super) async fn used_of(work: &mut Work, acts: &ActsRead, actions: &[action::Row<Read>], made: &[VersionRow<Read>], failing: &BTreeSet<Uuid>) -> Result<Used, Refusal> {
        let repeats = Prepared::select(&Query::select().columns(<RepeatRow>::columns()).from(RepeatColumn::Table).and_where(wall::holds(work.wall(), RepeatColumn::Wall)).to_owned())?;
        let repeats: Vec<RepeatRow<Read>> = work.select(repeats).await?;
        let started: BTreeMap<Uuid, Uuid> = actions.iter().map(|row| (row.trigger(), row.transaction())).collect();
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
        let mut used = Used::none();
        for row in &acts.triggers {
            let claim = row.claim();
            let recorded = match started.get(&claim.id()).and_then(|tx| vouched(*tx)) {
                Some(header) => {
                    let versions: Vec<VersionRow<Read>> = made_by.get(&header.id()).into_iter().flatten().cloned().collect();
                    Recorded::Answered(Outcome::recorded(header, &versions))
                }
                None => Recorded::Unvouched,
            };
            used.spend(claim.id(), claim.origin(), claim.custom(), Asked::new(claim.payload(), claim.agent(), claim.action()), recorded);
        }
        for row in &repeats {
            let recorded = match vouched(row.first()).map(|header| header.outcome()) {
                Some(transaction::outcome::Outcome::<crate::cause::Cause>::Refused(cause)) => Recorded::Answered(Outcome::repeated(row, cause)),
                Some(transaction::outcome::Outcome::<crate::cause::Cause>::Applied) | None => Recorded::Unvouched,
            };
            // What the repeat's trigger signed is read from its stored command, the one copy of it.
            let received = row.sent()?.signed()?;
            let claim = received.claim();
            used.spend(row.trigger(), claim.origin(), claim.custom(), Asked::new(claim.payload(), claim.agent(), claim.action()), recorded);
        }
        Ok(used)
    }
}
