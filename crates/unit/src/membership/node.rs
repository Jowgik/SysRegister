//! A node as held.

use crate::refusal::Refusal;
use base::id::Uuid;
use operators::rule::Headcount;
use std::collections::{BTreeMap, BTreeSet};

/// A member as a node holds it: a unit, or a node, each with the name of its kind and its own state; a node with the members it
/// holds, so a nested kind tells its inner node from its special member and reads what the inner node holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Member {
    /// A unit that is no node.
    Unit {
        /// The name of the unit's kind.
        kind: String,
        /// The unit's own state.
        state: String,
    },
    /// A node, with its own members.
    Node {
        /// The name of the node's membership kind.
        kind: String,
        /// The node's own state.
        state: String,
        /// The node's own members.
        members: BTreeSet<Uuid>,
    },
}

impl Member {
    /// The name of the member's kind.
    fn kind(&self) -> &str {
        match self {
            Self::Unit { kind, .. } | Self::Node { kind, .. } => kind,
        }
    }

    /// The member's own state.
    pub(super) fn state(&self) -> &str {
        match self {
            Self::Unit { state, .. } | Self::Node { state, .. } => state,
        }
    }

    /// The member in `state`, its kind and what it holds kept.
    pub(super) fn moved_to(self, state: &str) -> Self {
        match self {
            Self::Unit { kind, .. } => Self::Unit { kind, state: state.to_owned() },
            Self::Node { kind, members, .. } => Self::Node { kind, state: state.to_owned(), members },
        }
    }
}

/// A node as held: its state and its members, each with the member's kind and own state. Not checked until a kind judges it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub(super) state: String,
    pub(super) members: BTreeMap<Uuid, Member>,
}

impl Node {
    /// A node in `state` with no member yet.
    #[must_use]
    pub fn in_state(state: &str) -> Self {
        Self { state: state.to_owned(), members: BTreeMap::new() }
    }

    /// The node with the unit `member`, of the kind named `kind`, in `state`, among its members.
    #[must_use]
    pub fn with(mut self, member: Uuid, kind: &str, state: &str) -> Self {
        let _before = self.members.insert(member, Member::Unit { kind: kind.to_owned(), state: state.to_owned() });
        self
    }

    /// The node with the node `member`, of the membership kind named `kind`, in `state` and holding `members`, among its members.
    #[must_use]
    pub fn with_node(mut self, member: Uuid, kind: &str, state: &str, members: BTreeSet<Uuid>) -> Self {
        let _before = self.members.insert(member, Member::Node { kind: kind.to_owned(), state: state.to_owned(), members });
        self
    }

    /// The node's state.
    #[must_use]
    pub fn state(&self) -> &str {
        &self.state
    }

    /// How many members the node holds of each kind, in each state: the count of a node given whole. The writer keeps the same count of
    /// each node it holds and never makes it from the members (ADR 0020, decision 5).
    ///
    /// # Errors
    /// `Operator(CountOverflows)` for a count past the range of its integer.
    pub fn heads(&self) -> Result<Headcount, Refusal> {
        let mut heads = Headcount::none();
        for member in self.members.values() {
            heads.join(member.kind(), member.state())?;
        }
        Ok(heads)
    }

    /// The node's members.
    pub fn members(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.members.keys().copied()
    }
}
