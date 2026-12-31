//! Says what the act of a move does to the units standing on the wall.

use crate::command::{Changed, Changing};
use base::id::Uuid;
use record::fact::Stance;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::btree_map::Entry;

/// The data step of a move: the changes the act that moves the wall makes to the wall's own units, with the agent that signs them
/// (design.md 4.7: "a developer who wants the old units under the new rule at once moves them by a data step the developer signs, judged
/// and written with the move as one act").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataStep {
    /// The move carries none, or is asked with no act: it brings no unit to the version.
    Absent,
    /// The agent signs changes of these units, each with the attributes the step asserts of it.
    Signed {
        /// The agent of the act.
        agent: Uuid,
        /// The attributes asserted, by the unit.
        asserted: BTreeMap<Uuid, BTreeSet<Uuid>>,
    },
}

/// How one unit stands at a move, which says whether the rules of the version moved to judge it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reached<'a> {
    /// The move's act does not change it: it was made under a version before, and stays valid under the rules it was made under.
    MadeBefore,
    /// The move's data step changes it: the rules of the version moved to judge it, with the act that brings it.
    Brought {
        /// The agent that signs the step.
        agent: Uuid,
        /// The attributes the step asserts of the unit.
        asserted: &'a BTreeSet<Uuid>,
    },
}

impl DataStep {
    /// The data step of an act of `agent` that makes `changes`: absent when it changes no unit.
    #[must_use]
    pub fn of(agent: Uuid, changes: &[Changing]) -> Self {
        let mut asserted: BTreeMap<Uuid, BTreeSet<Uuid>> = BTreeMap::new();
        for change in changes {
            let Changed::Unit(unit) = change.changed() else { continue };
            let stated = change.facts().iter().filter(|ask| matches!(ask.stance(), Stance::Assert)).map(crate::command::FactAsk::attribute);
            match asserted.entry(unit) {
                Entry::Occupied(mut earlier) => earlier.get_mut().extend(stated),
                Entry::Vacant(first) => {
                    let _new = first.insert(stated.collect());
                }
            }
        }
        if asserted.is_empty() { Self::Absent } else { Self::Signed { agent, asserted } }
    }

    /// How `unit` stands at the move.
    #[must_use]
    pub fn reached(&self, unit: Uuid) -> Reached<'_> {
        match self {
            Self::Absent => Reached::MadeBefore,
            Self::Signed { agent, asserted } => match asserted.get(&unit) {
                Some(asserted) => Reached::Brought { agent: *agent, asserted },
                None => Reached::MadeBefore,
            },
        }
    }
}
