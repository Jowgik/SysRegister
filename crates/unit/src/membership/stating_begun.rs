//! The stating of a membership kind begun.

use crate::access::Access;
use crate::membership::direction::Direction;
use crate::membership::kind::Membership;
use crate::membership::states_named::named;
use crate::membership::stating::Stating;
use crate::records::Sensitivity;
use crate::refusal::Refusal;
use crate::rules::{Over, Rules};
use base::id::Uuid;
use std::collections::BTreeMap;

impl Membership {
    /// A kind over the states of its node kind and of its member kind, to be given a rule for each pair of them.
    ///
    /// # Errors
    /// `StatesNone` for no state on either side, `StateRepeated` for a state named twice, or the abstract unit's refusal of a
    /// name a text column does not hold.
    ///
    /// The node's state is held in its version as a fact of the attribute `state`, marked `mark` (design.md section 3: "a realized
    /// node has a state"), and a node begins in a state of `node_states`.
    ///
    /// A nested kind names its inner node's kind as a member kind is named: the abstract unit's refusal of a name a text column does
    /// not hold is this door's, for the stated kind and the decoded one alike.
    pub fn stating(state: Uuid, mark: Sensitivity, access: Access, node_states: &[&str], member_states: &[&str], direction: Direction) -> Result<Stating, Refusal> {
        let direction = match direction {
            Direction::Flat => Direction::Flat,
            Direction::Nested(inner) => Direction::Nested(base::text::named(&inner)?),
        };
        Ok(Stating { node_states: named(node_states)?, member_states: named(member_states)?, rules: BTreeMap::new(), direction, state, facts: BTreeMap::from([(state, mark)]), node_rules: Rules::none(Over::Node), access })
    }
}
