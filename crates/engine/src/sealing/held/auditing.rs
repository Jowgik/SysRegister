//! The audit of a wall.

use super::audited::Audited;
use super::finding_act::act_of;
use super::found::HeldBy;
use super::held_unit::HeldUnit;
use super::told::Told;
use super::why::Why;
use crate::refusal::Refusal;
use crate::sealing::{Blocks, Publications, Rows, Sealed};
use crate::store::Work;
use base::id::Uuid;
use seal::publish::Publication;
use seal::verify::Finding;
use std::collections::{BTreeMap, BTreeSet, HashMap};

impl Work {
/// Audit the wall: the units, nodes and origin keys every act that has a row failing its tag or the seal touched, held out. The
/// seal is compared with the wall's rows against `published`, the last head the sealer signed of the wall's blocks and of its log of
/// refusal units.
///
/// # Errors
/// The database's refusal, the units' refusal of a row it cannot read, or the seal's refusal of the comparison.
pub(crate) async fn audit(&mut self, published: &Publications) -> Result<Audited, Refusal> {
    let work = self;
    let publication = &published.blocks;
    let blocks = Blocks::read(work).await?;
    let mut rows = Rows::read(work, &blocks).await?;
    let refusals = rows.refusals_proven(work, &blocks, &published.refusals).await?;
    rows.holding_check = crate::sealing::HoldingCheck::Rebuilt;
    let tagged = rows.failing_acts(work).await?;
    let crate::sealing::Observation { observed, unsealed, made } = rows.observed(&blocks)?;
    let walked = rows.walked(&blocks);
    let mut more: BTreeSet<Finding<Refusal>> = rows.runs(work.wall(), &walked)?;
    more.extend(rows.paths(&blocks, &made)?);
    more.extend(rows.orphans());
    more.extend(rows.repeats_unsealed(&blocks));
    more.extend(refusals);
    more.extend(blocks.unreadable.iter().map(|sequence| Finding::<Refusal>::BlockChanged { sequence: *sequence }));
    let report = blocks.chain.verify(&observed, &unsealed, publication)?.with(more.into_iter().collect());
    let commits: HashMap<i64, Uuid> = walked.into_iter().collect();
    let mut held: BTreeMap<Uuid, HeldUnit> = tagged.touched.into_iter().map(|(unit, HeldBy { act, why })| (unit, HeldUnit { unit, act, why })).collect();
    let mut acts: BTreeMap<Uuid, Why> = tagged.acts.into_iter().map(|tx| (tx, Why::TagFailed)).collect();
    for finding in report.findings() {
        if let Some(HeldBy { act, why }) = act_of(finding, &commits) {
            let _first = acts.entry(act).or_insert(why);
        }
    }
    // The store against the anchored head (design.md:161-162): a store behind the head holds out the units of its last sealed
    // commit, and one ahead of or disagreeing with the head holds out the units of the transactions the head does not seal.
    let standing = publication.standing(blocks.chain.last());
    let mut rolled_back: Option<Uuid> = None;
    match standing {
        seal::head::Standing::Matched => {}
        seal::head::Standing::Behind => {
            if let Some((tx, _number)) = blocks.sealed.iter().max_by_key(|(_tx, under)| under.number) {
                rolled_back = Some(*tx);
                let _first = acts.entry(*tx).or_insert(Why::StoreRolledBack);
            }
        }
        seal::head::Standing::Mismatch => {
            if let Publication::Latest(head) = publication {
                // Every commit the head does not name, and the commit at the head's own number when its sealed head differs.
                for (tx, under) in &blocks.sealed {
                    if under.number > head.sequence() {
                        let _first = acts.entry(*tx).or_insert(Why::HeadMismatch);
                    }
                }
                // The block at the head's number, read by its number: when its stored head differs, the act it seals is held.
                if let Some((stored, sealed)) = blocks.numbered.get(&head.sequence())
                    && *stored != head.head()
                {
                    match sealed {
                        Sealed::Act(tx) => {
                            let _first = acts.entry(*tx).or_insert(Why::HeadMismatch);
                        }
                        Sealed::Repeat(_trigger) => {}
                    }
                }
            }
        }
    }
    let told = Told::read(work, acts).await?;
    for act in told.acts.keys() {
        rows.seed_act(*act);
    }
    for (act, failing) in &told.acts {
        for unit in rows.units_of(*act)?.into_iter().chain(failing.touched()) {
            let _first = held.entry(unit).or_insert_with(|| HeldUnit { unit, act: *act, why: failing.why.clone() });
        }
    }
    // A store behind the head is the reason its last commit's units and the units of every transaction no block names are held,
    // whatever row of them also fails: the rollback is the one a caller is told until the store is restored to the head.
    if let Some(act) = rolled_back {
        for unit in rows.units_of(act)? {
            let _behind = held.insert(unit, HeldUnit { unit, act, why: Why::StoreRolledBack });
        }
    }
    if let seal::head::Standing::Behind = standing {
        for transaction in &unsealed {
            rows.seed_act(*transaction);
            for unit in rows.units_of(*transaction)? {
                let _behind = held.insert(unit, HeldUnit { unit, act: *transaction, why: Why::StoreRolledBack });
            }
        }
    }
    for (act, why) in told.unread {
        let _first = held.entry(act).or_insert(HeldUnit { unit: act, act, why });
    }
    let versions = rows.latest_of(&held);
    Ok(Audited { held, versions, tags: tagged.tags, acts: told.acts.into_keys().collect() })
}
}
