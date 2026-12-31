//! What the kind judge reads of the wall.

use super::whole::Memory;
use crate::kind_rules::act_plan::{AssertedBy, Blocks, Declarer, InMeasure, Indexed, Pinning, Standing as KindStanding, Stated as FactStated};
use crate::kind_rules::kinds::JudgedUnder;
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use node::member::Member;
use node::roster::Joined;
use operators::rule::Headcount;
use record::fact::Stance;
use std::collections::{BTreeMap, BTreeSet};
use unit::unique::{Comparison, UniqueKey};

/// What the kind judge reads of the wall: the current assertion of a unit's or a node's fact and the nodes a kind pins with their
/// members, from memory, in the writer's turn.
impl KindStanding for Memory {
    fn fact(&self, unit: Uuid, attribute: Uuid) -> FactStated {
        if let Some(row) = self.last_fact(unit, attribute) {
            return match row.stance() {
                Stance::Assert => FactStated::Holds(row.value().clone()),
                Stance::Retract => FactStated::TakenBack,
            };
        }
        match self.node_rows.get(&unit).and_then(|rows| rows.last.get(&attribute)) {
            Some(last) => match last.stance() {
                Stance::Assert => FactStated::Holds(last.fact().value().clone()),
                Stance::Retract => FactStated::TakenBack,
            },
            None => FactStated::NeverStated,
        }
    }

    fn facts_of(&self, unit: Uuid) -> Vec<base::fact::Fact> {
        let mut held: BTreeMap<Uuid, base::fact::Fact> = self
            .facts
            .range((unit, Uuid::nil())..=(unit, Uuid::from_u128(u128::MAX)))
            .filter(|(_key, row)| matches!(row.stance(), Stance::Assert))
            .map(|((_unit, attribute), row)| (*attribute, base::fact::Fact::of(*attribute, row.value().clone())))
            .collect();
        for (attribute, row) in self.node_rows.get(&unit).into_iter().flat_map(|rows| &rows.last) {
            if matches!(row.stance(), Stance::Assert) {
                let _before = held.insert(*attribute, row.fact().clone());
            }
        }
        held.into_values().collect()
    }

    fn pin_of(&self, unit: Uuid) -> Pinning {
        // The pin carries the unit's own mod of its kind from its start row, the mod's one home (founder-rulings.md, 2026-11-19,
        // "do A"), so every later act on the unit is judged by its kind as the mod modifies it.
        if let Some(start) = self.starts.get(&unit) {
            return Pinning::Under(start.under().clone());
        }
        if self.grants.contains_key(&unit) {
            return Pinning::GrantNode;
        }
        match self.node_headers.get(&unit) {
            Some(header) => Pinning::Under(header.under().clone()),
            None => Pinning::UnknownUnit,
        }
    }

    fn units_pinned(&self, kind: &str) -> Vec<Uuid> {
        self.kind_units.get(kind).into_iter().flatten().copied().collect()
    }

    fn required_attributes(&self) -> Result<Vec<Uuid>, crate::cause::Cause> {
        self.required_facts(self.wall())
    }

    fn indexed(&self, declarer: &Declarer, attribute: Uuid, comparison: &Comparison) -> Indexed<'_> {
        self.marked(declarer, &UniqueKey::single(attribute, comparison.clone()))
    }

    fn indexed_key(&self, declarer: &Declarer, key: &UniqueKey) -> Indexed<'_> {
        self.marked(declarer, key)
    }

    fn agent_of(&self, unit: Uuid, attribute: Uuid) -> AssertedBy {
        match self.last_fact(unit, attribute) {
            Some(row) => match (row.stance(), self.agents.get(&row.tx())) {
                (Stance::Assert, Some(agent)) => AssertedBy::Agent(*agent),
                (Stance::Assert, None) => AssertedBy::TriggerHeldOut,
                (Stance::Retract, Some(_) | None) => AssertedBy::TakenBack,
            },
            None => AssertedBy::NeverStated,
        }
    }

    fn holding_of(&self, unit: Uuid, measure: Uuid) -> InMeasure {
        match self.holding(unit, measure) {
            Some(held) => InMeasure::Holds(held.balance()),
            None => InMeasure::NeverOpened,
        }
    }

    /// The nodes `unit` is a member of now, a unit or a node, read by the member's key in the roster.
    fn nodes_holding(&self, unit: Uuid) -> BTreeSet<Uuid> {
        let mut holding = BTreeSet::new();
        for member in [Member::Record(unit), Member::Node(unit)] {
            match self.roster.nodes_of(&member) {
                Joined::Ever(nodes) => holding.extend(nodes.iter().copied()),
                Joined::Never => {}
            }
        }
        holding
    }

    /// The current members of `node`, read by the node's key in the roster.
    fn members_of(&self, node: Uuid, _kind: &str) -> BTreeSet<Uuid> {
        self.member_ids(node)
    }

    /// Whether `node` holds `member`, a unit or a node, read by both keys in the roster.
    fn is_member(&self, node: Uuid, member: Uuid) -> bool {
        match self.roster.members(node) {
            Joined::Ever(members) => members.contains(&Member::Record(member)) || members.contains(&Member::Node(member)),
            Joined::Never => false,
        }
    }

    /// The kept count of the node's members, read by the node's key (`Census`).
    fn members_counted(&self, judged: &JudgedUnder<'_>, node: Uuid, kind: &str, without: &BTreeSet<Uuid>) -> Result<Headcount, Rule> {
        self.heads_in(self, judged,node, kind, without)
    }

    /// The kept count of the member's nodes, read by the member's key (`Census`).
    fn nodes_counted(&self, judged: &JudgedUnder<'_>, member: Uuid, kind: &str, without: &BTreeSet<Uuid>) -> Result<Headcount, Rule> {
        self.nodes_in(self, judged,member, kind, without)
    }

    fn blocks_containing(&self, _unit: Uuid) -> Blocks {
        Blocks::NotBuilt
    }

    fn nodes_pinned(&self, kind: &str) -> BTreeMap<Uuid, BTreeSet<Uuid>> {
        // A grant node pins no kind's units: it is the wall's gate, read apart.
        self.kind_nodes
            .get(kind)
            .into_iter()
            .flatten()
            .filter(|node| !self.grants.contains_key(*node))
            .map(|node| match self.roster.members(*node) {
                Joined::Ever(members) => (*node, members.iter().map(Member::id).collect()),
                Joined::Never => (*node, BTreeSet::new()),
            })
            .collect()
    }
}
