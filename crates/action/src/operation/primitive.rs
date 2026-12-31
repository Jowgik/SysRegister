//! The unit primitives.

use crate::refusal::Refusal;
use base::id::{self, Uuid};
use base::refusal::Refusal as UnitRefusal;

/// The unit primitives: what one act can call.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Operation {
    /// A unit starts, with the facts it states.
    Start,
    /// A unit states a fact.
    State,
    /// A unit takes a fact back.
    Retract,
    /// A member joins a node, or a node begins with its members.
    Join,
    /// A member leaves a node.
    Leave,
    /// Value moves by a path.
    Move,
    /// The wall declares a fact or a measure.
    Declare,
    /// The wall ends a declaration.
    End,
    /// The wall's first act: its first agent starts and the grant nodes of its first grants begin, with that agent their first
    /// member (`grant`). Allowed only while the wall holds no grant node.
    Found,
    /// The wall's origin gains a public key: a new key row, never an update (design.md E1).
    BeginKey,
    /// The wall's origin loses a key: a new row that names it, the key's own row untouched.
    EndKey,
    /// An agent creates a grant after founding (founder-rulings.md, the 2026-11-29 line, his "yes to three" to "May an act
    /// create a grant after founding"): a grant node begins with its holders, and for a read grant its record unit starts with
    /// the grant's facts. Never wider than the creator's own grants.
    Grant,
    /// An agent reads the facts of units (founder-rulings.md, the 2026-11-29 line, his "yes to three" to "May a read be an
    /// `Operation` that a grant names"): the grant of this operation names the attributes it opens and how far it reaches, on a
    /// record unit.
    Read,
    /// The wall erases sensitive fact values by destroying their keys (ADR 0012 step 2; founder ruling "own operation").
    Erase,
}

base::numbered!(Operation, number, Refusal::OperationUnknown | SentOperationUnknown, Start = 1, State = 2, Retract = 3, Join = 4, Leave = 5, Move = 6, Declare = 7, End = 8, Found = 9, BeginKey = 10, EndKey = 11, Grant = 12, Read = 13, Erase = 14);

impl Operation {
    /// The id of the action that calls the operation: the one id the operation has, derived from its number alone, so a claim names an
    /// action and the command it rides is held to the operation it calls (design.md E1; founder-rulings.md#trigger-and-action).
    ///
    /// # Errors
    /// `IdNotVersion7` if the derived id is not one; it is, for every operation.
    pub fn action(&self) -> Result<Uuid, UnitRefusal> {
        let mut seed = [0_u8; 32];
        for (slot, byte) in seed.iter_mut().zip(self.number().to_be_bytes()) {
            *slot = byte;
        }
        id::derive(seed, 0)
    }
}
