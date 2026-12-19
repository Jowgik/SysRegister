//! A nested pair of nodes judged by the direction of its kind.

use crate::membership::direction::Direction;
use crate::membership::kind::Membership;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeSet;

impl Membership {
    /// An outer node and the inner node it holds give direction: the outer node holds the inner node and `special` and
    /// nothing else, and `special` is not in the inner node. A flat kind has no direction to give.
    ///
    /// # Errors
    /// `NestingBroken`.
    pub fn directed(&self, special: Uuid, outer: &BTreeSet<Uuid>, inner_node: Uuid, inner: &BTreeSet<Uuid>) -> Result<(), Refusal> {
        match self.direction {
            Direction::Nested => {
                let outer_is_exact = *outer == BTreeSet::from([special, inner_node]);
                if outer_is_exact && !inner.contains(&special) { Ok(()) } else { Err(Refusal::NestingBroken) }
            }
            Direction::Flat => Err(Refusal::NestingBroken),
        }
    }
}
