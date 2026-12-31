//! Holds the count of every node's members and of every member's nodes.

use super::placed::Placed;
use super::tallied::Tallied;
use base::id::Uuid;
use operators::refusal::Refusal;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

/// How many members each node holds, and how many nodes each member is in, by kind and state (ADR 0020, decision 5; founder,
/// 2026-12-28, "yes"). It is the roster read with each unit's kind and state, held so a count rule reads it by one key and never
/// walks the members. It is made from the stored rows alone (`Memory::count_again`) and changed by each join, leave and state
/// move, so a restart and a replay make the same counts. A node or a member with nothing to count is not held, so two censuses of
/// the same rows are equal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Census {
    /// What each unit and node of a membership is counted as now: what a leave or a move takes out of the counts.
    placed: BTreeMap<Uuid, Placed>,
    /// The members of each node, by the node.
    members: BTreeMap<Uuid, Tallied>,
    /// The nodes of each member, by the member.
    nodes: BTreeMap<Uuid, Tallied>,
}

impl Census {
    /// No membership counted.
    pub(super) const fn none() -> Self {
        Self { placed: BTreeMap::new(), members: BTreeMap::new(), nodes: BTreeMap::new() }
    }

    /// What `id` is counted as, when a count holds it.
    pub(super) fn placed(&self, id: Uuid) -> Option<&Placed> {
        self.placed.get(&id)
    }

    /// The members of `node`, counted, when it holds any.
    pub(super) fn members(&self, node: Uuid) -> Option<&Tallied> {
        self.members.get(&node)
    }

    /// The nodes `member` is in, counted, when it is in any.
    pub(super) fn nodes(&self, member: Uuid) -> Option<&Tallied> {
        self.nodes.get(&member)
    }

    /// `id`, which no count holds yet, is counted as `stands` from its first join on (`join`).
    pub(super) fn place(&mut self, id: Uuid, stands: Placed) {
        let _none_before = self.placed.insert(id, stands);
    }

    /// `member` joins `node`, each counted as it is placed.
    ///
    /// # Errors
    /// `CountOverflows` for a count past the range of its integer, or a node or a member not placed (`place`).
    pub(super) fn join(&mut self, node: Uuid, member: Uuid) -> Result<(), Refusal> {
        let (node_as, member_as) = self.both(node, member)?;
        Self::put_in(&mut self.members, node, member, &member_as)?;
        Self::put_in(&mut self.nodes, member, node, &node_as)
    }

    /// `member` leaves `node`.
    ///
    /// # Errors
    /// `CountOverflows` when the member is not counted in the node: a count is never below zero.
    pub(super) fn leave(&mut self, node: Uuid, member: Uuid) -> Result<(), Refusal> {
        let (node_as, member_as) = self.both(node, member)?;
        Self::take_out(&mut self.members, node, member, &member_as)?;
        Self::take_out(&mut self.nodes, member, node, &node_as)?;
        for id in [node, member] {
            if !self.members.contains_key(&id) && !self.nodes.contains_key(&id) {
                let _counted_nowhere = self.placed.remove(&id);
            }
        }
        Ok(())
    }

    /// `id` stands as `now` in every count that holds it: `nodes`, the nodes it is in, and `members`, the members it holds. An id no
    /// count holds, or that stands as before, changes nothing.
    ///
    /// # Errors
    /// `CountOverflows` when a count does not hold it as it stood.
    pub(super) fn stand(&mut self, id: Uuid, now: Placed, nodes: &BTreeSet<Uuid>, members: &BTreeSet<Uuid>) -> Result<(), Refusal> {
        let was = match self.placed.get(&id) {
            Some(was) if *was != now => was.clone(),
            Some(_) | None => return Ok(()),
        };
        for node in nodes {
            Self::take_out(&mut self.members, *node, id, &was)?;
            Self::put_in(&mut self.members, *node, id, &now)?;
        }
        for member in members {
            Self::take_out(&mut self.nodes, *member, id, &was)?;
            Self::put_in(&mut self.nodes, *member, id, &now)?;
        }
        let _was = self.placed.insert(id, now);
        Ok(())
    }

    /// What `node` and `member` are counted as.
    fn both(&self, node: Uuid, member: Uuid) -> Result<(Placed, Placed), Refusal> {
        let node_as = self.placed.get(&node).cloned().ok_or(Refusal::CountOverflows)?;
        let member_as = self.placed.get(&member).cloned().ok_or(Refusal::CountOverflows)?;
        Ok((node_as, member_as))
    }

    /// `id`, standing as `placed`, counted under `key`.
    fn put_in(counts: &mut BTreeMap<Uuid, Tallied>, key: Uuid, id: Uuid, placed: &Placed) -> Result<(), Refusal> {
        match counts.entry(key) {
            Entry::Occupied(mut held) => held.get_mut().join(id, placed),
            Entry::Vacant(first) => first.insert(Tallied::none()).join(id, placed),
        }
    }

    /// `id`, counted as `placed` under `key`, counted there no more.
    fn take_out(counts: &mut BTreeMap<Uuid, Tallied>, key: Uuid, id: Uuid, placed: &Placed) -> Result<(), Refusal> {
        match counts.entry(key) {
            Entry::Occupied(mut held) => {
                held.get_mut().leave(id, placed)?;
                if held.get().is_empty() {
                    let _none_left = held.remove();
                }
                Ok(())
            }
            Entry::Vacant(_none) => Err(Refusal::CountOverflows),
        }
    }
}
