//! The reading of a wall's record for an export.

use super::by_unit::by_unit;
use super::chain::Chain;
use super::chain_of::chain_of;
use super::kind_rows::KindRows;
use super::sealing::Sealing;
use super::through::Through;
use super::whole::Export;
use crate::{Front, Opened};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::opening::{Reader as Opener, Revealed, SealedRow};
use engine::read::Read;
use engine::recorded::Entry;
use record::fact::FactRow;
use record::start::Start;
use record::state::VersionRow;
use std::collections::btree_map::Entry as MapEntry;
use std::collections::{BTreeMap, BTreeSet};
use transaction::outcome::Outcome;
use trigger::claim::Received;

impl Front {
    /// The wall's record through `through`, as `received`'s reader may read it: every unit started by an applied act at or before it,
    /// grouped by its kind, each with its versions and facts through that act.
    ///
    /// # Errors
    /// The proof's refusals; `HeadUnknown` for a wall with no act, or an act past the wall's last; the engine's refusals of the reads
    /// and of a sealed value that does not open; `FactOutsideVersion` for a fact row whose transaction made no version of its unit.
    pub(super) async fn exported(&self, opened: &Opened, received: &Received, through: Through) -> Result<Export, Refusal> {
        let wall = opened.writer.wall();
        let reader = self.proven(opened, received, &action::operation::Operation::Read).await?;
        let walls = self.walls(&opened.environment);
        let record = engine::recorded::Record::read(walls, &opened.writer).await?;
        let last = record.acts().iter().map(engine::recorded::Act::sequence).max().ok_or(Refusal::HeadUnknown)?;
        let through = match through {
            Through::Last => last,
            Through::At(asked) if asked <= last => asked,
            Through::At(_past) => return Err(Refusal::HeadUnknown),
        };
        let mut applied: BTreeSet<Uuid> = BTreeSet::new();
        let mut sealed = Vec::new();
        for act in record.acts().iter().filter(|act| act.sequence() <= through) {
            if let Entry::Act(header, _kept) = act.entry() {
                sealed.push(Sealing { sequence: act.sequence(), transaction: header.id(), trigger: header.trigger(), leaf: header.leaf() });
                match header.outcome() {
                    Outcome::Applied => {
                        let _new = applied.insert(header.id());
                    }
                    Outcome::Refused(_cause) => {}
                }
            }
        }
        let started: Vec<Start<Marked>> = walls.select(&opened.writer, &Read::<Start<Marked>>::of()?).await?.into_iter().filter(|start| applied.contains(&start.tx())).collect();
        // Each unit is held to the read grant's reach, as the units list holds it; each fact to what the grant reads.
        let scope = reader.scope(started.iter().map(Start::unit).collect()).await?;
        let starts: Vec<Start<Marked>> = started.into_iter().filter(|start| scope.reaches(start.unit())).collect();
        let units: BTreeSet<Uuid> = starts.iter().map(Start::unit).collect();
        let versions: Vec<VersionRow<Marked>> = walls.select(&opened.writer, &Read::<VersionRow<Marked>>::of()?).await?.into_iter().filter(|row| applied.contains(&row.tx()) && units.contains(&row.unit())).collect();
        let facts: Vec<FactRow<Marked>> = walls
            .select(&opened.writer, &Read::<FactRow<Marked>>::of()?)
            .await?
            .into_iter()
            .filter(|row| applied.contains(&row.tx()) && units.contains(&row.unit()) && scope.reads(row.attribute(), row.unit()))
            .collect();
        let mut versions = by_unit(&units, versions, VersionRow::<Marked>::unit)?;
        let mut facts = by_unit(&units, facts, FactRow::<Marked>::unit)?;
        // The service role, a key of the wall's own, is shown each sensitive value opened; every other reader the sealed bytes.
        let shown_to = walls.reader(&opened.writer, received, crate::now_micros()?).await?;
        let mut kinds: BTreeMap<String, Vec<Chain>> = BTreeMap::new();
        for start in &starts {
            let unit = start.unit();
            let unit_facts = facts.remove(&unit).ok_or(Refusal::UnitUnknown)?;
            let revealed = match &shown_to {
                Opener::Service(role) => opened.writer.reveal(role, unit, unit_facts.iter().map(SealedRow::of).collect()).await?,
                Opener::Ungranted => Revealed::nothing(wall),
            };
            let chain = chain_of(unit, versions.remove(&unit).ok_or(Refusal::UnitUnknown)?, &unit_facts, &revealed)?;
            match kinds.entry(String::from(start.under().name())) {
                MapEntry::Vacant(vacant) => {
                    let _inserted = vacant.insert(vec![chain]);
                }
                MapEntry::Occupied(mut held) => held.get_mut().push(chain),
            }
        }
        let names = self.labels(opened).await?;
        Ok(Export { wall, through, kinds: kinds.into_iter().map(|(kind, chains)| KindRows { kind, chains }).collect(), names, sealed })
    }
}
