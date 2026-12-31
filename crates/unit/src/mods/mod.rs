//! A mod: a single unit's own extension of its kind (founder, 2026-11-16: "a unit can have it's own extension/ mod of kinds.";
//! "all above atom takes mode"; "all take mods. that's how devs are going to extend"). A mod may add, tighten or loosen "as long
//! as the promises are kept" (2026-11-16), and is sealed ("yes. sealed"); a block has no issue with it, for "all of our systems
//! are one thing, just accumulated up" (2026-11-18), so the engine judges the mod against every block that contains the unit.
//! Here a mod is data the engine can apply, for every class of kind (Entity, Agent, Membership, Operation, Transaction): the kind it
//! modifies, the version of it, and the body the unit is held to instead, of the same class. It is made only by `Mod::of`,
//! its fields private, and read back only by `Mod::stored`. What the mod does to the kind, `Shift`, is each class's own
//! (`Shifts`), so the engine reads it and never guesses it.

pub mod against;
mod agent_shift;
pub mod change;
mod entity_shift;
mod making;
mod membership_shift;
mod mod_bytes;
mod mod_shift;
mod operation_shift;
pub mod shifted;
pub mod shifts;
mod transaction_shift;
pub mod unit_mod;

pub use against::Against;
pub use change::Change;
pub use shifted::{Shifted, shift_by};
pub use shifts::Shifts;
pub use unit_mod::Mod;

use crate::refusal::Refusal;
use base::words::{Said, Words};

/// Why a mod is refused, beside the refusals of the kinds it passes up. A mod that changes nothing is its own cause, and so is a mod
/// stated after a unit's start that the unit's standing breaks: each has its own code, so no two causes share one.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ModRefusal {
    /// A refusal of the kind's own classes, with its own code.
    Kind(Refusal),
    /// A mod that adds, tightens and loosens nothing of its kind: no act that states it writes anything.
    ChangesNothing,
    /// A mod stated after the unit's start that leaves the unit in a state the mod does not name.
    BreaksUnit,
}

base::coded! {
    ModRefusal passes [Kind = 1]
    ChangesNothing = base::Code::ModChangesNothing,
    BreaksUnit = base::Code::BreaksUnit,
}

impl ModRefusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Kind(passed) => passed.words(),
            Self::ChangesNothing => Said::Own(Words::new("The mod adds, tightens and loosens nothing of its kind.", "Change at least one part of the kind in the mod, or omit the mod.")),
            Self::BreaksUnit => Said::Own(Words::new("A mod stated after the unit's start leaves the unit in a state the mod does not name.", "Name the unit's current state in the mod, or move the unit to a state the mod names.")),
        }
    }
}

impl From<Refusal> for ModRefusal {
    fn from(passed: Refusal) -> Self {
        Self::Kind(passed)
    }
}
