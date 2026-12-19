//! Reads the nodes the act's membership kinds are judged by, as they stand after the act, into the plan.

use crate::cause::Cause;
use crate::command::{Changed, Content};
use crate::kind_rules::act_plan::block::Block;
use crate::kind_rules::act_plan::followed::Followed;
use crate::kind_rules::act_plan::heard::Heard;
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::pinning::Pinning;
use crate::kind_rules::act_plan::seen::Seen;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use node::change::Step;
use record::start::Under;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use unit::membership::Node;

impl ActPlan {
    /// The nodes of every membership kind the act's memberships and node changes touch, as they stand after the act, each kind's
    /// with the nodes its rules need to judge the act as they would judge every node of the kind: every node of the kind that holds
    /// a member of a node the act touches, or a node the act touches as a member, or a member that leaves one (design.md section 3:
    /// "Current members and count are keyed reads"). Every node of the kind stood under its rules before the act, each act judged
    /// and each move judged against every node (`judge::carry`), and the act changes only the nodes it touches and the members of
    /// those; so a node size, a member's count of nodes, a pair and a member set the act can break are each among these, read by
    /// key, and the cost of an act does not grow with the nodes of the wall. Where a member's count has a floor, a member of a node
    /// reached only through another is judged too, so the nodes are followed through their members until none is new.
    pub(super) fn blocks_of(mut self, content: &Content, standing: &impl Standing, kinds: &WallKinds) -> Result<Self, Cause> {
        let mut begun_with: BTreeMap<Uuid, BTreeSet<Uuid>> = BTreeMap::new();
        // Keyed by unit: the kind each unit the act starts is realized under.
        let started: BTreeMap<Uuid, Under> = content.starts().iter().map(|starting| (starting.unit(), starting.kind().clone())).collect();
        let mut pinned: BTreeMap<Uuid, Under> = BTreeMap::new();
        for begun in content.links().begun() {
            if content.grants(begun.id()).is_none() {
                let _new = pinned.insert(begun.id(), begun.under().clone());
                let _members = begun_with.insert(begun.id(), begun.members().iter().map(|member| member.id()).collect());
            }
        }
        let steps = content.links().steps();
        let touched_nodes = steps.iter().map(|(_member, node, _step)| *node).chain(content.changes().iter().flat_map(|change| match change.changed() {
            Changed::Node(node) => BTreeSet::from([node]),
            Changed::Unit(member) => standing.nodes_holding(member),
        }));
        for node in touched_nodes {
            if let std::collections::btree_map::Entry::Vacant(unread) = pinned.entry(node) {
                match standing.pin_of(node) {
                    Pinning::Under(pin) => {
                        let _pin = unread.insert(pin);
                    }
                    Pinning::GrantNode | Pinning::UnknownUnit => {}
                }
            }
        }
        // The act's joins and leaves keyed by the node they are of, each node's in the order asked: read by key below.
        let mut steps_at: BTreeMap<Uuid, Vec<(Uuid, Step)>> = BTreeMap::new();
        for (member, node, step) in &steps {
            let group = match steps_at.entry(*node) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(first) => first.insert(Vec::new()),
            };
            group.push((member.id(), step.clone()));
        }
        // The members of a node after the act: those it is begun with, or those it holds now read by its key, with the act's joins
        // and leaves of it.
        let members_after = |node: Uuid, kind: &str| -> BTreeSet<Uuid> {
            let mut members = match begun_with.get(&node) {
                Some(begun) => begun.clone(),
                None => standing.members_of(node, kind),
            };
            for (member, step) in steps_at.get(&node).into_iter().flatten() {
                match step {
                    Step::Join => {
                        let _new = members.insert(*member);
                    }
                    Step::Leave => {
                        let _was = members.remove(member);
                    }
                }
            }
            members
        };
        // The nodes the act touches keyed by the name of the kind each is pinned to, with every pin of that name: a pin's nodes are
        // read by its name's key, never by a scan of every node touched.
        let mut named: BTreeMap<&str, (BTreeSet<&Under>, Vec<Uuid>)> = BTreeMap::new();
        for (node, pin) in &pinned {
            let (pins, nodes) = match named.entry(pin.name()) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(first) => first.insert((BTreeSet::new(), Vec::new())),
            };
            let _new = pins.insert(pin);
            nodes.push(*node);
        }
        let mut after: BTreeMap<Under, BTreeMap<Uuid, BTreeSet<Uuid>>> = BTreeMap::new();
        for (name, (pins, nodes)) in &named {
            for pin in pins {
                let floor = Self::member_floor(kinds, pin).map_err(Cause::Kind)?;
                let mut sets: BTreeMap<Uuid, BTreeSet<Uuid>> = BTreeMap::new();
                // Who the nodes the rules read are reached through: each node the act touches of the kind, as a member of other nodes,
                // each of its members after the act, and each member the act takes out of one.
                let mut reach: Vec<Uuid> = Vec::new();
                for node in nodes {
                    let members = members_after(*node, name);
                    reach.push(*node);
                    reach.extend(members.iter().copied());
                    for (member, step) in steps_at.get(node).into_iter().flatten() {
                        if *step == Step::Leave {
                            reach.push(*member);
                        }
                    }
                    let _new = sets.insert(*node, members);
                }
                let mut asked: BTreeSet<Uuid> = BTreeSet::new();
                while let Some(member) = reach.pop() {
                    if !asked.insert(member) {
                        continue;
                    }
                    for node in standing.nodes_holding(member) {
                        if sets.contains_key(&node) || !standing.pin_of(node).names(pin.name()) {
                            continue;
                        }
                        let members = members_after(node, pin.name());
                        match floor {
                            Followed::Members => reach.extend(members.iter().copied()),
                            Followed::Touched => {}
                        }
                        let _new = sets.insert(node, members);
                    }
                }
                let _first = after.insert((*pin).clone(), sets);
            }
        }
        let edits = Self::edits_of(content);
        for (pin, sets) in after {
            let mut held: BTreeMap<Uuid, Node> = BTreeMap::new();
            let mut seen: BTreeMap<Uuid, Seen> = BTreeMap::new();
            for (node, members) in sets {
                let facts = Self::facts_after(&edits, standing, node)?;
                let state = Self::state_in(kinds, &pin, &facts).map_err(Cause::Kind)?;
                let mut judged = Node::in_state(&state);
                let mut heard = Vec::with_capacity(members.len());
                for member in members {
                    let member_facts = Self::facts_after(&edits, standing, member)?;
                    let member_pin = match started.get(&member) {
                        Some(pin) => pin.clone(),
                        None => match standing.pin_of(member) {
                            Pinning::Under(pin) => pin,
                            Pinning::GrantNode | Pinning::UnknownUnit => return Err(Cause::Kind(Rule::NodeStateUnreadable)),
                        },
                    };
                    let member_state = Self::state_in(kinds, &member_pin, &member_facts).map_err(Cause::Kind)?;
                    judged = judged.with(member, &member_state);
                    heard.push(Heard { id: member, kind: member_pin.name().to_owned(), state: member_state, facts: Self::listed(&member_facts) });
                }
                if pinned.contains_key(&node) {
                    let _new = seen.insert(node, Seen { facts: Self::listed(&facts), members: heard });
                }
                let _kept = held.insert(node, judged);
            }
            self = self.block(Block::of(pin, held, seen));
        }
        Ok(self)
    }
}
