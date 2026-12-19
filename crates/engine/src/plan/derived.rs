//! The holdings an act's paths leave.

use crate::command::Content;
use crate::halt::Halt;
use crate::memory::Memory;
use crate::plan::whole::Plan;
use base::id::Uuid;
use record::line::Lines;
use record::start::Standing;
use record::value::{Holding, Holdings, Sides};
use std::collections::{BTreeMap, BTreeSet};
use transaction::Transaction;

impl Plan {
    /// The holdings the act's paths leave: each unit a path changes, in each measure, as its holding was before the act
    /// (held in memory) and the net of the paths make it, held to the unit's own sides (the starting
    /// units' as the act states them). A unit the act starts has no holding before.
    pub(super) fn derived(memory: &Memory, wall: Uuid, transaction: &Transaction<crate::cause::Cause, base::mark::Lent>, command: &Content, existing: &Standing, lines: &mut Lines) -> Result<Holdings, Halt> {
        let nets = transaction.nets()?;
        let mut sides: BTreeMap<Uuid, Sides> = command.starts().iter().map(|starting| (starting.unit(), starting.sides())).collect();
        let mut named: BTreeSet<Uuid> = BTreeSet::new();
        for unit in nets.units() {
            if sides.contains_key(&unit) {
                continue;
            }
            let start = existing.found(wall, unit)?;
            let _own = sides.insert(unit, start.sides());
            let _first = named.insert(unit);
        }
        let mut before: BTreeMap<(Uuid, Uuid), Holding> = BTreeMap::new();
        for (unit, measure, _net) in nets.measured().filter(|(unit, _measure, _net)| named.contains(unit)) {
            if let Some(holding) = memory.holding(unit, measure) {
                let _earlier = before.insert((unit, measure), holding.clone());
            }
        }
        Ok(Holdings::of(&nets, &sides, &before, lines)?)
    }
}
