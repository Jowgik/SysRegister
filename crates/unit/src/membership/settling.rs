//! What an act changes of the nodes of one membership kind, judged by the counts kept of them.

use crate::membership::count::Count;
use crate::membership::direction::Direction;
use crate::membership::duplicates::Duplicates;
use crate::membership::judged::Judged;
use crate::membership::kind::Membership;
use crate::membership::node::Node;
use crate::membership::pairs::Pairs;
use crate::refusal::Refusal;
use base::id::Uuid;
use operators::rule::Headcount;
use std::collections::{BTreeMap, BTreeSet};

/// What an act changes of the nodes of one membership kind, as the act leaves it (ADR 0020, decision 5): each node it touches by its
/// state and the count of its members, and each member whose state or count of nodes the act changes by its state and the count of
/// the kind's nodes it is in. The members themselves are held only where the kind declares a rule over which members they are: the
/// nodes of a nested kind whole, and, for pair uniqueness or no duplicate nodes, the ids of each node's members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settling {
    nodes: BTreeMap<Uuid, (String, Headcount)>,
    members: BTreeMap<Uuid, (String, Headcount)>,
    nested: BTreeMap<Uuid, Node>,
    sets: BTreeMap<Uuid, BTreeSet<Uuid>>,
}

impl Settling {
    /// No node and no member yet.
    #[must_use]
    pub const fn none() -> Self {
        Self { nodes: BTreeMap::new(), members: BTreeMap::new(), nested: BTreeMap::new(), sets: BTreeMap::new() }
    }

    /// With the node `node`, touched by the act, in `state` with the members `heads` counts.
    #[must_use]
    pub fn with_node(mut self, node: Uuid, state: &str, heads: Headcount) -> Self {
        let _before = self.nodes.insert(node, (state.to_owned(), heads));
        self
    }

    /// With the member `member` in `state`, in the nodes of the kind `heads` counts.
    #[must_use]
    pub fn with_member(mut self, member: Uuid, state: &str, heads: Headcount) -> Self {
        let _before = self.members.insert(member, (state.to_owned(), heads));
        self
    }

    /// With the touched node `node` of a nested kind, whole.
    #[must_use]
    pub fn with_nested(mut self, node: Uuid, whole: Node) -> Self {
        let _before = self.nested.insert(node, whole);
        self
    }

    /// With the ids of the members of each node a pair or a member set is compared among.
    #[must_use]
    pub fn with_sets(mut self, sets: BTreeMap<Uuid, BTreeSet<Uuid>>) -> Self {
        self.sets = sets;
        self
    }

    /// How many members the touched node `node` holds of each kind, in each state.
    #[must_use]
    pub fn heads_of(&self, node: Uuid) -> Option<&Headcount> {
        self.nodes.get(&node).map(|(_state, heads)| heads)
    }
}

impl Membership {
    /// What an act changes settles under every rule: the rules of `admits`, in its order, each read from the counts `after` holds. The
    /// nodes and members the act does not change stood under the rules before it. A member in no node of the kind is held by none
    /// of its rules.
    ///
    /// # Errors
    /// `NestingBroken`, `StateUnknown`, `NodeSizeWrong`, `MemberDegreeWrong`, `PairRepeated` or `NodeDuplicated`; `NodeUnknown` for a
    /// touched node whose members a rule of the kind compares and `after` does not hold.
    pub fn settles(&self, after: &Settling) -> Result<(), Refusal> {
        match &self.direction {
            Direction::Flat => {}
            Direction::Nested(inner) => {
                for node in after.nodes.keys() {
                    self.nested_holds(inner, after.nested.get(node).ok_or(Refusal::NodeUnknown)?)?;
                }
            }
        }
        for (state, heads) in after.nodes.values() {
            self.size_holds(state, heads, &Judged::Settled)?;
        }
        for (state, heads) in after.members.values().filter(|(_state, heads)| heads.total() > 0) {
            self.degree_holds(state, |node_state| heads.in_state(node_state).map_err(Refusal::from), &Judged::Settled)?;
        }
        if !self.compares_sets() {
            return Ok(());
        }
        if !after.nodes.keys().all(|node| after.sets.contains_key(node)) {
            return Err(Refusal::NodeUnknown);
        }
        self.pairs_held(after.sets.values().map(|members| members.iter().copied()))?;
        self.duplicates_held(after.sets.values().cloned())
    }

    /// One node of a flat kind, alone, in `node_state` with the members `heads` counts, settles under every rule: what `admits` gives
    /// for that node and no other. No pair and no member set is held twice by one node.
    ///
    /// # Errors
    /// `StateUnknown`, `NodeSizeWrong` or `MemberDegreeWrong`.
    pub fn settles_alone(&self, node_state: &str, heads: &Headcount) -> Result<(), Refusal> {
        self.size_holds(node_state, heads, &Judged::Settled)?;
        for (_kind, member_state, _count) in heads.each() {
            self.degree_holds(member_state, |state| Ok(usize::from(state == node_state)), &Judged::Settled)?;
        }
        Ok(())
    }

    /// Whether the kind compares which members its nodes hold: pair uniqueness, or no duplicate nodes.
    #[must_use]
    pub fn compares_sets(&self) -> bool {
        matches!(self.pairs, Pairs::Once) || matches!(self.duplicates, Duplicates::Refused)
    }

    /// Whether a rule of the kind bounds how many nodes a member is in: a kind that states every such count any refuses none.
    #[must_use]
    pub fn bounds_members(&self) -> bool {
        self.rules.values().any(|(_per_node, per_member)| *per_member != Count::any())
    }
}
