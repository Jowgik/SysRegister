//! Keeps each agent's refusals since its last applied act.

use super::whole::Memory;
use crate::cause::Cause;
use action::operation::Called;
use base::id::Uuid;
use std::collections::BTreeMap;

/// One refusal of an agent since its last applied act: the operation it called, the cause, and the transaction that recorded
/// it in full (Decided 2026-11-14b, A: "two refusals are the same when they share the agent, the operation called and the cause
/// with no applied act of that agent between them"). An agent holds one for each operation and cause it was refused by since its
/// last applied act, in the order they were first recorded; an agent whose last act applied, or who has none, holds none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusing {
    pub(super) called: Called<Cause>,
    pub(super) cause: Cause,
    pub(super) first: Uuid,
}

impl Refusing {
    /// The refusal joins `agent`'s refusals in `refusals`, keyed by what was called and the cause: the first refusal of a key
    /// is kept, a later one of the same key repeats it.
    pub(super) fn kept_in(self, refusals: &mut BTreeMap<Uuid, BTreeMap<(Called<Cause>, Cause), Uuid>>, agent: Uuid) {
        let of_agent = match refusals.entry(agent) {
            std::collections::btree_map::Entry::Occupied(held) => held.into_mut(),
            std::collections::btree_map::Entry::Vacant(first) => first.insert(BTreeMap::new()),
        };
        let _first_kept = of_agent.entry((self.called, self.cause)).or_insert(self.first);
    }
}

impl Memory {
    /// The agent's act kept: an applied act clears its refusals, a refused one, recorded in full by `transaction`, joins them.
    pub fn acted(&mut self, agent: Uuid, called: Called<Cause>, outcome: transaction::outcome::Outcome<crate::cause::Cause>, transaction: Uuid) {
        match outcome {
            transaction::outcome::Outcome::<crate::cause::Cause>::Applied => {
                let _cleared = self.refusals.remove(&agent);
            }
            transaction::outcome::Outcome::<crate::cause::Cause>::Refused(cause) => {
                Refusing { called, cause, first: transaction }.kept_in(&mut self.refusals, agent);
            }
        }
    }
}
