//! The starts of one wall, held by unit.

use super::start_row::Start;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use std::collections::{BTreeMap, BTreeSet};

/// The starts the engine read of one wall, held by unit: what they say of a unit is asked of the `Standing` itself, never of a
/// slice a caller scans (audit O16, P13). Made only by `Start::held`, which holds one start of a unit, so no caller files a start
/// under another unit's key or another wall's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    wall: Uuid,
    starts: BTreeMap<Uuid, Start<Read>>,
}

impl Start<Read> {
    /// The starts of `wall` that were read, held by unit.
    ///
    /// # Errors
    /// `RowForeign` when one is of another wall; `UnitAlreadyStarted` when two of them are one unit's.
    pub fn held(wall: Uuid, read: Vec<Self>) -> Result<Standing, Refusal> {
        let mut starts = BTreeMap::new();
        for start in read {
            if start.wall != wall {
                return Err(Refusal::RowForeign);
            }
            if starts.insert(start.unit, start).is_some() {
                return Err(Refusal::UnitAlreadyStarted);
            }
        }
        Ok(Standing { wall, starts })
    }
}

impl Standing {
    /// The start of `unit` in `wall`: connected, a unit a fact, a holding or a version names has a start.
    ///
    /// # Errors
    /// `UnitUnknown` when no start is the unit's.
    pub fn found(&self, wall: Uuid, unit: Uuid) -> Result<&Start<Read>, Refusal> {
        if wall != self.wall {
            return Err(Refusal::UnitUnknown);
        }
        self.starts.get(&unit).ok_or(Refusal::UnitUnknown)
    }

    /// The units that have a start.
    #[must_use]
    pub fn units(&self) -> Vec<Uuid> {
        self.starts.keys().copied().collect()
    }

    /// Whether every one of `units` may start in `wall`, a unit starting once: the one place `UnitAlreadyStarted` is asked.
    ///
    /// # Errors
    /// `UnitAlreadyStarted` when a unit has a start here, or is named twice among `units`.
    pub fn vacant(&self, wall: Uuid, units: &[Uuid]) -> Result<(), Refusal> {
        let mut named = BTreeSet::new();
        for unit in units {
            if (wall == self.wall && self.starts.contains_key(unit)) || !named.insert(*unit) {
                return Err(Refusal::UnitAlreadyStarted);
            }
        }
        Ok(())
    }
}
