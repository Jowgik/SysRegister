//! Reads the nodes the act's membership kinds are judged by, as they stand after the act, into the plan.

use crate::cause::Cause;
use crate::command::{Changed, Content};
use crate::kind_rules::act_plan::after_act::AfterAct;
use crate::kind_rules::act_plan::block::Block;
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::pinning::Pinning;
use crate::kind_rules::act_plan::seen::Seen;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::kinds::{Held, JudgedUnder, WallKinds};
use base::id::Uuid;
use record::start::Under;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use unit::membership::{Direction, Settling};

impl ActPlan {
    /// What the act changes of the nodes of every membership kind its memberships and node changes touch, as they stand after the act:
    /// each node it touches by the count of its members, and each member whose state or count of nodes it changes by the count of its
    /// nodes, both kept by the standing and read by key (ADR 0020, decision 5; design.md section 3: "Current members and count are keyed
    /// reads"). Every node of the kind stood under its rules before the act, each act judged and each move judged against every node
    /// (`judge::carry`), and the act changes only the nodes it touches and the members of those; so a node size, a member's count of
    /// nodes, a pair and a member set the act can break are each among these, and the cost of an act grows with neither the nodes of the
    /// wall nor the members of a node. The members themselves are read only where a rule is over them: a nested kind, pair uniqueness, no
    /// duplicate nodes, and a node rule that reads their facts.
    pub(super) fn blocks_of(mut self, content: &Content, standing: &impl Standing, judged: &JudgedUnder<'_>) -> Result<Self, Cause> {
        let begun = content.links().begun().iter().filter(|begun| content.grants(begun.id()).is_none());
        let pinned: BTreeMap<Uuid, Under> = begun.map(|begun| (begun.id(), begun.under().clone())).collect();
        let pinned = Self::with_outer_nodes(Self::with_touched_nodes(pinned, content, standing), standing, judged.kinds())?;
        // The nodes the act touches keyed by the name of the kind each is pinned to, with every pin of that name: a pin's nodes are
        // read by its name's key, never by a scan of every node touched.
        let mut named: BTreeMap<&str, (BTreeSet<&Under>, BTreeSet<Uuid>)> = BTreeMap::new();
        for (node, pin) in &pinned {
            let (pins, nodes) = match named.entry(pin.name()) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(first) => first.insert((BTreeSet::new(), BTreeSet::new())),
            };
            let _new = pins.insert(pin);
            let _new = nodes.insert(*node);
        }
        let after = AfterAct::of(content, standing, judged);
        for (pins, nodes) in named.values() {
            for pin in pins {
                self = self.block(Self::block_after(pin, nodes, &after)?);
            }
        }
        Ok(self)
    }

    /// What the act changes of the nodes of the kind `pin` names, `touched` the nodes of it the act touches.
    ///
    /// # Errors
    /// The refusal of `WallKinds::resolved`; the refusals of `AfterAct`, of a state or a value that cannot be read among them.
    fn block_after(pin: &Under, touched: &BTreeSet<Uuid>, after: &AfterAct<'_, impl Standing>) -> Result<Block, Cause> {
        let name = pin.name();
        let held = after.kinds().resolved(pin).map_err(Cause::Kind)?;
        let body = match held.as_ref() {
            Held::Membership(kind) => kind.body(),
            // A kind of another class judges no node: its own check refuses them (`Held::checks`).
            Held::Agent(_) | Held::Entity(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => return Ok(Block::settling(pin.clone(), Settling::none(), BTreeMap::new())),
        };
        let judged: BTreeSet<Uuid> = touched.iter().copied().chain(after.holding_edited(touched, name)).collect();
        let mut settling = Settling::none();
        let mut states: BTreeMap<Uuid, String> = BTreeMap::new();
        let mut seen: BTreeMap<Uuid, Seen> = BTreeMap::new();
        for node in &judged {
            let facts = after.facts(*node)?;
            let state = Self::state_in(after.kinds(), pin, &facts).map_err(Cause::Kind)?;
            settling = settling.with_node(*node, &state, after.heads_of(*node, name)?);
            match body.direction() {
                Direction::Flat => {}
                Direction::Nested(_) => settling = settling.with_nested(*node, after.whole(*node, name, &state)?),
            }
            if touched.contains(node) {
                let members = if body.node_rules().reads_members() { Some(after.heard(*node, name)?) } else { None };
                let _first = seen.insert(*node, Seen { facts: Self::listed(&facts), members });
            }
            let _first = states.insert(*node, state);
        }
        // A member's count of nodes is judged only where the kind bounds one: a kind that states every such count any refuses none.
        if body.bounds_members() {
            for member in after.members_changed(&judged, name, body.state()) {
                let nodes = after.nodes_of(member, name, &states, body.state())?;
                // A member in no node of the kind is held by none of its rules.
                if nodes.total() > 0 {
                    let (_pin, state) = after.stands(member)?;
                    settling = settling.with_member(member, &state, nodes);
                }
            }
        }
        if body.compares_sets() {
            let mut sets = after.sets(touched, name);
            for node in judged.difference(touched) {
                let _held = sets.insert(*node, after.members_of(*node, name));
            }
            settling = settling.with_sets(sets);
        }
        Ok(Block::settling(pin.clone(), settling, seen))
    }

    /// `pinned` with the nodes the act joins, leaves or changes, and those that hold a unit it changes, each under the kind it is
    /// pinned to.
    fn with_touched_nodes(mut pinned: BTreeMap<Uuid, Under>, content: &Content, standing: &impl Standing) -> BTreeMap<Uuid, Under> {
        let steps = content.links().steps();
        let touched_nodes = steps.iter().map(|(_member, node, _step)| *node).chain(content.changes().iter().flat_map(|change| match change.changed() {
            Changed::Node(node) => BTreeSet::from([node]),
            Changed::Unit(member) => standing.nodes_holding(member),
        }));
        for node in touched_nodes {
            if let Entry::Vacant(unread) = pinned.entry(node) {
                match standing.pin_of(node) {
                    Pinning::Under(pin) => {
                        let _pin = unread.insert(pin);
                    }
                    Pinning::GrantNode | Pinning::UnknownUnit => {}
                }
            }
        }
        pinned
    }

    /// `pinned` with every outer node that holds one of its nodes. An inner node the act touches is judged with the outer node that
    /// holds it (design.md section 3: "the rest in a node nested inside it"): each node holding a node pinned here, of a kind nested in
    /// that node's kind, is pinned too, and so up every level of nesting, each read by key.
    ///
    /// # Errors
    /// The refusal of `ActPlan::nests`.
    fn with_outer_nodes(mut pinned: BTreeMap<Uuid, Under>, standing: &impl Standing, kinds: &WallKinds) -> Result<BTreeMap<Uuid, Under>, Cause> {
        let mut climbing: Vec<(Uuid, String)> = pinned.iter().map(|(node, pin)| (*node, pin.name().to_owned())).collect();
        while let Some((node, name)) = climbing.pop() {
            for outer in standing.nodes_holding(node) {
                if pinned.contains_key(&outer) {
                    continue;
                }
                match standing.pin_of(outer) {
                    Pinning::Under(outer_pin) => {
                        if Self::nests(kinds, &outer_pin, &name).map_err(Cause::Kind)? {
                            climbing.push((outer, outer_pin.name().to_owned()));
                            let _new = pinned.insert(outer, outer_pin);
                        }
                    }
                    Pinning::GrantNode | Pinning::UnknownUnit => {}
                }
            }
        }
        Ok(pinned)
    }
}
