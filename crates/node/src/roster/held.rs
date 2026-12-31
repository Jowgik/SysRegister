//! What a roster holds.

use super::joined::Joined;
use super::standing::Standing;
use super::tally::Tally;
use crate::member::Member;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// The memberships of one wall as their last rows leave them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Roster {
    pub(super) wall: Uuid,
    pub(super) standing: BTreeMap<(Uuid, Member), Standing>,
    pub(super) tally: BTreeMap<Uuid, Tally>,
    pub(super) of_node: BTreeMap<Uuid, BTreeSet<Member>>,
    pub(super) of_member: BTreeMap<Member, BTreeSet<Uuid>>,
    /// The nodes whose stored members form a nesting loop, from `graph::Roster::loops` at load: held out and named, never read.
    pub(super) looped: BTreeSet<Uuid>,
}

impl Roster {
    /// An empty roster of `wall`.
    #[must_use]
    pub const fn empty(wall: Uuid) -> Self {
        Self { wall, standing: BTreeMap::new(), tally: BTreeMap::new(), of_node: BTreeMap::new(), of_member: BTreeMap::new(), looped: BTreeSet::new() }
    }

    /// The nodes whose stored members form a nesting loop, in order: held out and named, never read by the engine.
    #[must_use]
    pub fn looped(&self) -> &BTreeSet<Uuid> {
        &self.looped
    }

    /// Whether any id in `named` is a node whose stored members form a nesting loop.
    #[must_use]
    pub fn loops_among(&self, named: &BTreeSet<Uuid>) -> bool {
        named.iter().any(|id| self.looped.contains(id))
    }

    /// The current members of `node`, in order, or `Never` for a node nobody has joined.
    #[must_use]
    pub fn members(&self, node: Uuid) -> Joined<'_, Member> {
        match self.of_node.get(&node) {
            Some(members) => Joined::Ever(members),
            None => Joined::Never,
        }
    }

    /// Every current membership, the node and its member, in the order of the nodes: what a reader makes its own index of the roster
    /// from.
    pub fn memberships(&self) -> impl Iterator<Item = (Uuid, &Member)> {
        self.of_node.iter().flat_map(|(node, members)| members.iter().map(move |member| (*node, member)))
    }

    /// The nodes `member` meets now, in order, or `Never` for a member that never joined a node.
    #[must_use]
    pub fn nodes_of(&self, member: &Member) -> Joined<'_, Uuid> {
        match self.of_member.get(member) {
            Some(nodes) => Joined::Ever(nodes),
            None => Joined::Never,
        }
    }
}
