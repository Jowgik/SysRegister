//! What a rule judges.

use super::acts::Acts;
use super::balance::Balance;
use super::crowd::Crowd;
use super::earlier::Earlier;
use super::headcount::Headcount;
use super::holdings::Holdings;
use super::judged::Judged;
use super::keyed::keyed;
use super::member::Member;
use super::node::Node;
use super::node_member::NodeMember;
use super::seated::Seated;
use crate::refusal::Refusal;
use crate::value::Value;
use base::fact::{Fact, FactValue};
use base::id::Uuid;
use std::collections::BTreeSet;

/// What a rule judges: the unit's id and facts, or no unit, one member, the node and all its members, and the act's time. Every
/// fact, every stated attribute, every earlier agent and every holding is held keyed, so an operand reads it by its key and nothing
/// is searched.
#[derive(Debug, Clone)]
pub struct Context<'a> {
    pub(super) unit: Judged<'a>,
    pub(super) member: Seated<'a>,
    pub(super) node: Node<'a>,
    pub(super) act_time: Value,
    pub(super) acts: Acts,
    pub(super) holdings: Holdings,
}

impl<'a> Context<'a> {
    /// The context of an act at `act_time`.
    ///
    /// # Errors
    /// `Unit(TimeBeforeEpoch)` for a time before 1970.
    pub fn of(unit_id: Uuid, unit_facts: &'a [Fact], member: &Member<'a>, act_time: i64) -> Result<Self, Refusal> {
        Ok(Self {
            unit: Judged::Unit { id: unit_id, facts: keyed(unit_facts) },
            member: Seated::of(member),
            node: Node::Outside,
            act_time: Value::Fact(FactValue::time(act_time).map_err(Refusal::Unit)?),
            acts: Acts::Unknown,
            holdings: Holdings::Unknown,
        })
    }

    /// The context of an operation an act calls at `act_time` that touches no unit: no unit, no member and no node, so a rule that
    /// reads a unit is refused and one that reads only the time is judged.
    ///
    /// # Errors
    /// `Unit(TimeBeforeEpoch)` for a time before 1970.
    pub fn of_no_unit(act_time: i64) -> Result<Self, Refusal> {
        Ok(Self {
            unit: Judged::NoUnit,
            member: Seated::Absent,
            node: Node::Outside,
            act_time: Value::Fact(FactValue::time(act_time).map_err(Refusal::Unit)?),
            acts: Acts::Unknown,
            holdings: Holdings::Unknown,
        })
    }

    /// The context of a node at `act_time`: the node's id and facts, and all its members. The node is the unit a rule is about,
    /// so `Holder::Unit` and `Holder::Node` both read its facts.
    ///
    /// # Errors
    /// `Unit(TimeBeforeEpoch)` for a time before 1970.
    pub fn of_node(node: Uuid, node_facts: &'a [Fact], members: &'a [NodeMember<'a>], act_time: i64) -> Result<Self, Refusal> {
        Self::of_crowd(node, node_facts, Crowd::Listed(members), act_time)
    }

    /// The context of a node at `act_time` whose members are counted: the node's id and facts, and `heads`, how many members stand
    /// under each kind, in each state, which every count reads (ADR 0020, decision 5). `listed` is every member one by one, given when a
    /// rule reads their facts (`Rule::reads_members`); without it such a rule is refused, never judged over no member.
    ///
    /// # Errors
    /// `Unit(TimeBeforeEpoch)` for a time before 1970.
    pub fn of_counted_node(node: Uuid, node_facts: &'a [Fact], heads: &'a Headcount, listed: Option<&'a [NodeMember<'a>]>, act_time: i64) -> Result<Self, Refusal> {
        Self::of_crowd(node, node_facts, Crowd::Counted { heads, listed }, act_time)
    }

    /// The context of a node at `act_time` with its members as `crowd` holds them.
    fn of_crowd(node: Uuid, node_facts: &'a [Fact], crowd: Crowd<'a>, act_time: i64) -> Result<Self, Refusal> {
        Ok(Self {
            unit: Judged::Unit { id: node, facts: keyed(node_facts) },
            member: Seated::Absent,
            node: Node::Itself { crowd },
            act_time: Value::Fact(FactValue::time(act_time).map_err(Refusal::Unit)?),
            acts: Acts::Unknown,
            holdings: Holdings::Unknown,
        })
    }

    /// This context with the node it is in: its facts and all its members, for the operands that read them.
    #[must_use]
    pub fn in_node(mut self, node: Uuid, node_facts: &'a [Fact], members: &'a [NodeMember<'a>]) -> Self {
        self.node = Node::Around { id: node, facts: keyed(node_facts), members };
        self
    }

    /// This context with the act: who acts, which facts of the unit it states, and who asserted facts before it, each keyed.
    #[must_use]
    pub fn with_act(mut self, agent: Uuid, stated: BTreeSet<Uuid>, earlier: &[Earlier]) -> Self {
        self.acts = Acts::Known {
            agent,
            stated,
            earlier: earlier.iter().map(|each| ((each.unit, each.attribute), each.agent)).collect(),
        };
        self
    }

    /// This context with the holdings the act leaves, keyed by unit and measure, for the operands that read one.
    #[must_use]
    pub fn with_balances(mut self, balances: &[Balance]) -> Self {
        self.holdings = Holdings::Known(balances.iter().map(|balance| ((balance.unit, balance.measure), balance.minor)).collect());
        self
    }
}
