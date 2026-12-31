//! What a context holds of one holder.

use super::context::Context;
use super::holder::Holder;
use super::holdings::Holdings;
use super::judged::Judged;
use super::keyed::held;
use super::node::Node;
use super::seated::Seated;
use crate::refusal::Refusal;
use crate::value::Value;
use base::fact::{Fact, FactType, FactValue};
use base::id::Uuid;
use std::collections::BTreeMap;

impl<'a> Context<'a> {
    /// The unit judged: its id and its facts.
    ///
    /// # Errors
    /// `UnitNotGiven` for a context of no unit (`of_no_unit`).
    pub(super) fn judged(&self) -> Result<(Uuid, &BTreeMap<Uuid, &'a Fact>), Refusal> {
        match &self.unit {
            Judged::Unit { id, facts } => Ok((*id, facts)),
            Judged::NoUnit => Err(Refusal::UnitNotGiven),
        }
    }

    pub(super) fn facts_of(&self, holder: Holder) -> Result<&BTreeMap<Uuid, &'a Fact>, Refusal> {
        match (holder, &self.member) {
            (Holder::Unit, Seated::Absent | Seated::Present { .. }) => Ok(self.judged()?.1),
            (Holder::Member, Seated::Present { facts, .. }) => Ok(facts),
            (Holder::Member, Seated::Absent) => Err(Refusal::MemberNotGiven),
            (Holder::Peer, Seated::Absent | Seated::Present { .. }) => Err(Refusal::NodeRuleNeedsMemberSpan),
            (Holder::Node, Seated::Absent | Seated::Present { .. }) => match &self.node {
                Node::Outside => Err(Refusal::NodeNotGiven),
                Node::Around { facts, .. } => Ok(facts),
                Node::Itself { .. } => Ok(self.judged()?.1),
            },
        }
    }

    /// The id of the holder: the unit, the member or the node.
    pub(super) fn id_of(&self, holder: Holder) -> Result<Uuid, Refusal> {
        match (holder, &self.member) {
            (Holder::Unit, Seated::Absent | Seated::Present { .. }) => Ok(self.judged()?.0),
            (Holder::Node, Seated::Absent | Seated::Present { .. }) => self.node_id(),
            (Holder::Member, Seated::Present { id, .. }) => Ok(*id),
            (Holder::Member, Seated::Absent) => Err(Refusal::MemberNotGiven),
            (Holder::Peer, Seated::Absent | Seated::Present { .. }) => Err(Refusal::NodeRuleNeedsMemberSpan),
        }
    }

    /// The id of the node the context is in: the node's own, or the unit's when the unit judged is the node.
    pub(super) fn node_id(&self) -> Result<Uuid, Refusal> {
        match &self.node {
            Node::Outside => Err(Refusal::NodeNotGiven),
            Node::Around { id, .. } => Ok(*id),
            Node::Itself { .. } => Ok(self.judged()?.0),
        }
    }

    pub(super) fn holding(&self, holder: Holder, measure: Uuid) -> Result<Value, Refusal> {
        match &self.holdings {
            Holdings::Unknown => Err(Refusal::HoldingsNotGiven),
            Holdings::Known(held) => {
                let unit = self.id_of(holder)?;
                let minor = held.get(&(unit, measure)).ok_or(Refusal::HoldingMissing)?;
                Ok(Value::Fact(FactValue::amount(*minor).map_err(Refusal::Unit)?))
            }
        }
    }

    fn fact(&self, holder: Holder, attribute: Uuid) -> Result<&'a Fact, Refusal> {
        held(self.facts_of(holder)?, attribute)
    }

    pub(super) fn read(&self, holder: Holder, attribute: Uuid, fact_type: &FactType) -> Result<Value, Refusal> {
        Self::value_of(self.fact(holder, attribute)?, fact_type)
    }
}
