//! What a node membership kind is.

use crate::access::Access;
use crate::membership::count::Count;
use crate::membership::direction::Direction;
use crate::membership::duplicates::Duplicates;
use crate::membership::member_kinds::MemberKinds;
use crate::membership::pairs::Pairs;
use crate::records::Sensitivity;
use crate::rules::Rules;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// A node membership kind: its states, its count rules per state, its pair rule and its direction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Membership {
    pub(super) node_states: BTreeSet<String>,
    pub(super) member_states: BTreeSet<String>,
    pub(super) rules: BTreeMap<(String, String), (Count, Count)>,
    pub(super) pairs: Pairs,
    pub(super) duplicates: Duplicates,
    pub(super) direction: Direction,
    pub(super) state: Uuid,
    pub(super) facts: BTreeMap<Uuid, Sensitivity>,
    pub(super) node_rules: Rules,
    pub(super) access: Access,
    pub(super) member_kinds: MemberKinds,
}

impl crate::records::Describes for Membership {
    fn described(&self) -> &BTreeMap<Uuid, Sensitivity> {
        &self.facts
    }
}

impl Membership {
    /// Whether the kind's nodes and their members may be changed by a primitive act (join, leave, a fact of a node) or only through
    /// an operation (design.md 4.4); stated with the kind.
    #[must_use]
    pub fn access(&self) -> Access {
        self.access.clone()
    }

    /// The attribute the node's state is stated by.
    #[must_use]
    pub const fn state(&self) -> Uuid {
        self.state
    }

    /// Whether a node of the kind may be in `state`: one of the node states the kind declares.
    #[must_use]
    pub fn names_node_state(&self, state: &str) -> bool {
        self.node_states.contains(state)
    }

    /// The member kinds the kind declares.
    #[must_use]
    pub const fn member_kinds(&self) -> &MemberKinds {
        &self.member_kinds
    }

    /// Whether two nodes may hold the same members.
    #[must_use]
    pub fn duplicates(&self) -> Duplicates {
        self.duplicates.clone()
    }

    /// Whether a pair of members may join once only.
    #[must_use]
    pub fn pairs(&self) -> Pairs {
        self.pairs.clone()
    }

    /// The rules the kind declares over a node and its members, in the order declared.
    #[must_use]
    pub const fn node_rules(&self) -> &Rules {
        &self.node_rules
    }

    /// The direction.
    #[must_use]
    pub fn direction(&self) -> Direction {
        self.direction.clone()
    }

    /// The states of the node kind, in order.
    #[must_use]
    pub const fn node_states(&self) -> &BTreeSet<String> {
        &self.node_states
    }

    /// The states of the member kind, in order.
    #[must_use]
    pub const fn member_states(&self) -> &BTreeSet<String> {
        &self.member_states
    }

    /// The rule for members in `member_state` of nodes in `node_state`: how many such members a node holds, and how many such
    /// nodes a member is in.
    #[must_use]
    pub fn rule(&self, node_state: &str, member_state: &str) -> Option<(Count, Count)> {
        self.rules.get(&(node_state.to_owned(), member_state.to_owned())).cloned()
    }

    /// Every rule of the kind, a borrow of the kind's own: the node state, the member state, how many such members a node holds and
    /// how many such nodes a member is in, in the order of the states.
    pub fn counts(&self) -> impl Iterator<Item = (&str, &str, &Count, &Count)> + '_ {
        self.rules.iter().map(|((node_state, member_state), (per_node, per_member))| (node_state.as_str(), member_state.as_str(), per_node, per_member))
    }
}
