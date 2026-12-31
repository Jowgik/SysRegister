//! The node a context is in.

use super::crowd::Crowd;
use super::node_member::NodeMember;
use base::fact::Fact;
use base::id::Uuid;
use std::collections::BTreeMap;

/// The node a context is in: none, a node around the unit with its id, facts and members, or the unit itself, when the rule
/// judged is the node's own. Each case holds what it has once.
#[derive(Debug, Clone)]
pub enum Node<'a> {
    /// The context is of a unit in no node.
    Outside,
    /// The unit is in this node.
    Around {
        /// The node.
        id: Uuid,
        /// The node's facts, keyed by attribute.
        facts: BTreeMap<Uuid, &'a Fact>,
        /// All the node's members.
        members: &'a [NodeMember<'a>],
    },
    /// The unit judged is the node: its id and facts are the unit's.
    Itself {
        /// The node's members.
        crowd: Crowd<'a>,
    },
}
