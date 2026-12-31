//! The rule that nesting is acyclic.

use super::held::Roster;
use super::joined::Joined;
use super::set_of::set_of;
use crate::change::{Draft, Step};
use crate::member::Member;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// The edges between nodes one request's changes have made so far: each node joined into another, and each taken out. Held
/// beside the roster, which the request does not change (`absorb` does, once the act is written).
#[derive(Debug)]
pub struct Nesting {
    /// Each node joined into another by the request, by the node: the nodes it joined.
    pub(super) joined: BTreeMap<Uuid, BTreeSet<Uuid>>,
    /// Each (node, parent) edge the request took out.
    pub(super) left: BTreeSet<(Uuid, Uuid)>,
}

impl Roster {
    /// Takes `draft` into the request's nesting, or refuses it: a node that joins a node is an edge from the one to the other, and
    /// an edge that makes a node a member of itself or closes a loop of nodes is `NodeLoop` (docs/design.md, section 2: "Nesting
    /// is acyclic"; founder-rulings.md#place, "A"). It is decided from this roster, the memberships the writer holds, and the
    /// edges the request's earlier changes made, so no read of the database is made.
    pub(super) fn nest(&self, nesting: &mut Nesting, draft: &Draft) -> Result<(), Refusal> {
        let Member::Node(inner) = draft.member() else {
            return Ok(());
        };
        match draft.step() {
            Step::Join => {
                if inner == draft.node() || self.reaches(nesting, draft.node(), inner) {
                    return Err(Refusal::NodeLoop);
                }
                let _gone = nesting.left.remove(&(inner, draft.node()));
                let _new = set_of(&mut nesting.joined, inner).insert(draft.node());
            }
            Step::Leave => {
                let _gone = set_of(&mut nesting.joined, inner).remove(&draft.node());
                let _new = nesting.left.insert((inner, draft.node()));
            }
        }
        Ok(())
    }

    /// The nodes `node` is a member of now, as the roster holds them and the request's earlier changes leave them.
    fn parents_in(&self, nesting: &Nesting, node: Uuid) -> BTreeSet<Uuid> {
        let mut parents: BTreeSet<Uuid> = match self.nodes_of(&Member::Node(node)) {
            Joined::Ever(held) => held.iter().copied().filter(|parent| !nesting.left.contains(&(node, *parent))).collect(),
            Joined::Never => BTreeSet::new(),
        };
        parents.extend(nesting.joined.get(&node).into_iter().flatten().copied());
        parents
    }

    /// Whether `target` is `from` or a node `from` is inside, through any number of nodes.
    fn reaches(&self, nesting: &Nesting, from: Uuid, target: Uuid) -> bool {
        let mut seen: BTreeSet<Uuid> = BTreeSet::new();
        let mut pending = vec![from];
        while let Some(node) = pending.pop() {
            if node == target {
                return true;
            }
            if seen.insert(node) {
                pending.extend(self.parents_in(nesting, node));
            }
        }
        false
    }
}
