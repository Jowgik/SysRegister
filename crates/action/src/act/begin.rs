//! The beginning of an act.

use super::act_unit::Act;
use super::action_id::derived;
use super::entry::Entry;
use crate::action_unit::Action;
use crate::node::Row as NodeRow;
use crate::node::Used;
use crate::refusal::Refusal;
use ::node::Node;
use ::node::fact::Checked;
use ::node::link::Linked;
use ::node::member::Member;
use base::fact::Facts;
use record::state::VersionRow;
use transaction::Transaction;
use transaction::outcome::{Cause, Outcome};
use trigger::{Proven, Trigger};

impl<C: Cause, F: Checked> Act<C, F> {
    /// An act begun by `trigger` over its transaction: the act's node is begun here, its id issued from the trigger, its wall
    /// the trigger's, at the transaction's time, stating `stated` (an approval among them). No caller gives the node an id, a
    /// wall, a transaction or a time. The act calls `called` and enters by `level`; its node's record holds both.
    ///
    /// # Errors
    /// The node's refusals; the transaction unit's `TriggerDisagrees`; `RefusedActReaches`; `VersionOfAnotherWall`;
    /// `VersionOfAnotherTransaction`; the refusals of the action and the changes, passed up.
    pub fn begin(trigger: Proven, stated: Vec<F>, transaction: Transaction<C>, versions: &[VersionRow], facts: Facts, entry: Entry<C>) -> Result<Self, Refusal> {
        Self::begin_linking(trigger, stated, transaction, versions, facts, Linked::none(), entry)
    }

    /// As `begin`, the act also making the memberships its request asked and the nodes it began (`Linked`, decided by
    /// `Asked::admit`).
    ///
    /// # Errors
    /// As `begin`.
    pub fn begin_linking(
        trigger: Proven,
        stated: Vec<F>,
        transaction: Transaction<C>,
        versions: &[VersionRow],
        facts: Facts,
        linked: Linked<F>,
        entry: Entry<C>,
    ) -> Result<Self, Refusal> {
        let Entry { called, level, used, trigger: trigger_under, action: action_under } = entry;
        let header = transaction.header();
        // Every refusal of the header, its disagreement with the trigger among them, keeps its own code.
        header.agrees_with(trigger.wall(), trigger.id()).map_err(Refusal::Transaction)?;
        let trigger = Trigger::written(trigger, header.id(), trigger_under)?;
        let node = Node::of_act(&trigger, header.time(), stated)?;
        if matches!(header.outcome(), Outcome::Refused(_)) && (!versions.is_empty() || !linked.is_empty()) {
            return Err(Refusal::RefusedActReaches);
        }
        let wall = trigger.wall();
        let id = header.id();
        let node_id = node.header().id();
        let action_id = derived(&trigger)?;
        let action = Action::parse(header, action_id, node_id, action_under, facts)?;
        if matches!(header.outcome(), Outcome::Applied) && used == Used::Nothing {
            return Err(Refusal::AppliedWithoutGrant);
        }
        let act_node = NodeRow::of(wall, node_id, id, called, level, used);
        // The act node's members are derived from the act: its trigger, its action, its transaction and each unit its
        // transaction changed. They are written as no membership row.
        let mut members = vec![Member::Trigger(trigger.id()), Member::Action(action_id), Member::Transaction(id)];
        let mut changed = std::collections::BTreeSet::new();
        for version in versions {
            if version.wall() != wall {
                return Err(Refusal::VersionOfAnotherWall);
            }
            if version.tx() != id {
                return Err(Refusal::VersionOfAnotherTransaction);
            }
            // A unit a transaction changed is a member once: its versions are one for each unit (a transaction states one
            // membership once).
            if !changed.insert(version.unit()) {
                return Err(Refusal::Node(::node::refusal::Refusal::ChangeRepeated));
            }
            members.push(Member::Record(version.unit()));
        }
        let linked = linked.into_parts(wall, id)?;
        // A node whose facts the act changed is a member of the act's node once, as a unit it changed is (Decided 2026-11-14b,
        // C): its version is of this wall and this transaction.
        let mut touched = std::collections::BTreeSet::new();
        for state in linked.changed() {
            let version = state.version();
            if version.wall() != wall {
                return Err(Refusal::VersionOfAnotherWall);
            }
            if version.tx() != id {
                return Err(Refusal::VersionOfAnotherTransaction);
            }
            if !touched.insert(version.node()) {
                return Err(Refusal::Node(::node::refusal::Refusal::ChangeRepeated));
            }
            members.push(Member::Node(version.node()));
        }
        Ok(Self { trigger, node, act_node, action, transaction, linked, members })
    }
}
