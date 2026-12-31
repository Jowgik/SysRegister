//! A nested pair of nodes judged by the direction of its kind.

use crate::membership::direction::Direction;
use crate::membership::kind::Membership;
use crate::membership::node::{Member, Node};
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
        match &self.direction {
            Direction::Nested(_inner) => {
                let outer_is_exact = *outer == BTreeSet::from([special, inner_node]);
                if outer_is_exact && !inner.contains(&special) { Ok(()) } else { Err(Refusal::NestingBroken) }
            }
            Direction::Flat => Err(Refusal::NestingBroken),
        }
    }

    /// `node`, an outer node of a kind nested in the kind named `inner` (design.md section 3: "the special member sits in the outer
    /// node, the rest in a node nested inside it"), holds exactly one node of that kind and exactly one other member, the special one,
    /// and the special member is not inside the inner node (`directed`).
    ///
    /// # Errors
    /// `NestingBroken` for no node of the inner kind, two of them, no special member or more than one, or the special member inside
    /// the inner node.
    pub(super) fn nested_holds(&self, inner: &str, node: &Node) -> Result<(), Refusal> {
        let mut inners = node.members.iter().filter_map(|(id, member)| match member {
            Member::Node { kind, members, .. } if kind == inner => Some((*id, members)),
            Member::Node { .. } | Member::Unit { .. } => None,
        });
        let (Some((inner_node, inside)), None) = (inners.next(), inners.next()) else {
            return Err(Refusal::NestingBroken);
        };
        let mut others = node.members.keys().filter(|id| **id != inner_node);
        let (Some(special), None) = (others.next(), others.next()) else {
            return Err(Refusal::NestingBroken);
        };
        let outer: BTreeSet<Uuid> = node.members.keys().copied().collect();
        self.directed(*special, &outer, inner_node, inside)
    }
}
