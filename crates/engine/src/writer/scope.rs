//! Decides what a reader reaches.

use super::applying::Applying;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeMap;

impl Applying {
    /// The gate's answer for a read by `by` over `units`, from the writer's memory: for an agent, each attribute its read grants open
    /// and which of the units it owns or holds authority over, an agent holding no read grant refused with `NotGranted`; for the
    /// platform, every attribute declared, over the whole wall, which asks no unit's owner.
    pub(super) fn read_scope_of(&self, by: crate::grant::ReadBy, units: Vec<Uuid>) -> Result<crate::grant::ReadScope, Refusal> {
        match by {
            crate::grant::ReadBy::Agent(agent) => {
                let opens = crate::grant::decide_read(&self.memory.read_grants_of(agent), &[]).map_err(Refusal::Node)?;
                let owns = units.into_iter().filter(|unit| self.memory.acts_for(agent, *unit)).collect();
                Ok(crate::grant::ReadScope::of(opens, owns))
            }
            crate::grant::ReadBy::Platform => Ok(crate::grant::ReadScope::whole(self.memory.kinds().declared_attributes())),
        }
    }

    /// `agent` is a current member of a grant node of the wall, from the writer's memory (`Memory::held_by`, the one reading of the grants
    /// an agent holds): a grant is held while its holder is a member, so one that left every grant node is refused with `NotGranted`.
    pub(super) fn granted_to(&self, agent: Uuid) -> Result<(), Refusal> {
        if self.memory.held_by(agent).is_empty() { Err(Refusal::Node(node::refusal::Refusal::NotGranted)) } else { Ok(()) }
    }

    /// How many units of each kind `by` reaches, from the writer's memory by the rule of `read_scope_of`: every unit of the kind when
    /// the read grant reaches the wall, else the units it owns or holds authority over; a kind none of whose units it reaches is left
    /// out. The database is not read.
    pub(super) fn unit_counts_of(&self, by: &crate::grant::ReadBy) -> Result<BTreeMap<String, usize>, Refusal> {
        let mut counts = BTreeMap::new();
        for (kind, units) in self.memory.units_by_kind() {
            let scope = self.read_scope_of(by.clone(), units.iter().copied().collect())?;
            let reached = if scope.reaches_wall() { units.len() } else { units.iter().filter(|unit| scope.reaches(**unit)).count() };
            if reached > 0 {
                let _earlier = counts.insert(kind.clone(), reached);
            }
        }
        Ok(counts)
    }
}
