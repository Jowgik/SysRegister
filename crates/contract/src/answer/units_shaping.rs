//! Shapes the units of a kind from their start rows.

use crate::answer::units::{UnitAnswer, UnitsAnswer};
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read as Marked;
use record::start::Start;
use std::collections::BTreeMap;

impl UnitAnswer {
    /// The unit `start` started, shown on the `version` of its kind, its start time read from `times`, the time of each starting act.
    ///
    /// # Errors
    /// `TransactionUnknown` for a unit whose starting act has no time among `times`.
    pub fn of(start: &Start<Marked>, version: i64, times: &BTreeMap<Uuid, i64>) -> Result<Self, Refusal> {
        let started_at = *times.get(&start.tx()).ok_or(Refusal::TransactionUnknown)?;
        Ok(Self { unit: start.unit().to_string(), kind: String::from(start.under().name()), version, transaction: start.tx().to_string(), started_at })
    }

    /// The units `starts` started, each shown on the version of its kind its start row names, in the order given.
    ///
    /// # Errors
    /// As `of`.
    pub fn started(starts: &[Start<Marked>], times: &BTreeMap<Uuid, i64>) -> Result<Vec<Self>, Refusal> {
        starts.iter().map(|start| Self::of(start, start.under().version(), times)).collect()
    }
}

impl UnitsAnswer {
    /// The units of `kind` from the start rows `starts` of that kind, in the order they were started: a unit's id is a version 7 id, so
    /// its order is the order of its time. Each unit is shown on `version`, the version of the kind its wall holds now (design.md 4.7:
    /// "Every unit is on the version its wall holds, and old entries keep the version they were made under"); the unit's start row keeps
    /// the version it was made under, which the versions read shows. `times` holds the time of each starting act.
    ///
    /// # Errors
    /// As `UnitAnswer::of`.
    pub fn of(kind: &str, version: i64, starts: &[Start<Marked>], times: &BTreeMap<Uuid, i64>) -> Result<Self, Refusal> {
        let mut rows: Vec<&Start<Marked>> = starts.iter().collect();
        rows.sort_by_key(|row| row.unit());
        let units = rows.into_iter().map(|row| UnitAnswer::of(row, version, times)).collect::<Result<_, _>>()?;
        Ok(Self { kind: String::from(kind), units })
    }
}
