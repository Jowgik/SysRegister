//! The reading of a fact's current value.

use super::condition::Contained;
use super::scalar::Scalar;
use super::scalar_of::scalar_of;
use crate::Front;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::read::Read;
use record::fact::{FactRow, Stance};
use record::start::Start;
use record::state::VersionRow;
use std::collections::{BTreeMap, BTreeSet};
use store::keyed::page::Sort;
use store::stored::Cell;

impl Front {
    /// The current value of the fact `attribute` of each of `units`, through the typed reads of its rows and of the units' versions: of
    /// each unit the line with the highest (unit version, line), as `Lined::current` chooses it, taken only when it asserts.
    ///
    /// # Errors
    /// As `current_values`; `StoredKindMismatch` for a value no order takes (`scalar_of`).
    async fn current_of(&self, opened: &crate::Opened, units: &BTreeSet<Uuid>, attribute: Uuid) -> Result<BTreeMap<Uuid, Scalar>, Refusal> {
        let mut held = BTreeMap::new();
        for (unit, value) in self.current_values(opened, units, attribute).await? {
            let _none = held.insert(unit, scalar_of(&value)?);
        }
        Ok(held)
    }

    /// The current value of the fact `attribute` of each of `units` that holds one now, each row read through the engine's typed read
    /// and its tag checked: the one read of a current value this route makes, for an order's cursor and for contains.
    ///
    /// # Errors
    /// `FactOutsideVersion` for a fact row whose transaction made no version of its unit; the engine's refusals of the reads.
    async fn current_values(&self, opened: &crate::Opened, units: &BTreeSet<Uuid>, attribute: Uuid) -> Result<BTreeMap<Uuid, FactValue>, Refusal> {
        if units.is_empty() {
            return Ok(BTreeMap::new());
        }
        let walls = self.walls(&opened.environment);
        let asked: Vec<Cell> = units.iter().map(|unit| Cell::Id(*unit)).collect();
        let stated = Read::<FactRow<Marked>>::of()?
            .equals(store::record::fact::FactColumn::Attribute, Cell::Id(attribute))
            .among(store::record::fact::FactColumn::Unit, asked.clone());
        let rows: Vec<FactRow<Marked>> = walls.select(&opened.writer, &stated).await?;
        let made = Read::<VersionRow<Marked>>::of()?.among(store::record::state::VersionColumn::Unit, asked);
        let versions: Vec<VersionRow<Marked>> = walls.select(&opened.writer, &made).await?;
        let numbers: BTreeMap<(Uuid, Uuid), i64> = versions.iter().map(|row| ((row.unit(), row.tx()), row.version())).collect();
        let mut last: BTreeMap<Uuid, ((i64, i64), Option<FactValue>)> = BTreeMap::new();
        for row in &rows {
            // The versions are read after the facts, and a fact's version is in its own act: one that is not there is a record not whole.
            let version = *numbers.get(&(row.unit(), row.tx())).ok_or(Refusal::FactOutsideVersion)?;
            let place = (version, row.line());
            let value = match row.stance() {
                Stance::Assert => Some(row.value().clone()),
                Stance::Retract => None,
            };
            let later = match last.get(&row.unit()) {
                Some((held, _value)) => place > *held,
                None => true,
            };
            if later {
                let _earlier = last.insert(row.unit(), (place, value));
            }
        }
        Ok(last.into_iter().filter_map(|(unit, (_place, value))| value.map(|held| (unit, held))).collect())
    }

    /// The rows of `read` whose unit's current value of each contains condition's fact holds its part by its comparison; every row when
    /// the query names no contains.
    pub(super) async fn holding(&self, opened: &crate::Opened, read: Vec<Start<Marked>>, contained: &[Contained]) -> Result<Vec<Start<Marked>>, Refusal> {
        let mut kept = read;
        for condition in contained {
            let units: BTreeSet<Uuid> = kept.iter().map(Start::unit).collect();
            let values = self.current_values(opened, &units, condition.attribute).await?;
            kept.retain(|start| values.get(&start.unit()).is_some_and(|value| condition.comparison.contains(value, &condition.part)));
        }
        Ok(kept)
    }

    /// The current value of the ordered fact of `unit`, none when the page has no order or the unit holds no such fact: what a cursor
    /// at `unit` stands on.
    pub(super) async fn ordered_value(&self, opened: &crate::Opened, order: Option<&(Sort, Uuid)>, unit: Uuid) -> Result<Option<Scalar>, Refusal> {
        match order {
            Some((_sort, attribute)) => Ok(self.current_of(opened, &BTreeSet::from([unit]), *attribute).await?.remove(&unit)),
            None => Ok(None),
        }
    }
}
