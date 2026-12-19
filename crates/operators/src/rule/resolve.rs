//! An operand's value in a context.

use super::acts::Acts;
use super::context::Context;
use super::holder::Holder;
use super::operand::Operand;
use super::seated::Seated;
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::value::Value;
use base::fact::FactValue;

impl Context<'_> {
    pub(super) fn resolve(&self, operand: &Operand) -> Result<Value, Refusal> {
        match operand {
            Operand::Fact { holder, attribute, fact_type } => self.read(holder.clone(), *attribute, fact_type.clone()),
            Operand::Identity(Holder::Unit) => Ok(Value::Id(self.judged()?.0)),
            Operand::Identity(Holder::Node) => Ok(Value::Id(self.node_id()?)),
            Operand::Identity(Holder::Member) => match &self.member {
                Seated::Present { id, .. } => Ok(Value::Id(*id)),
                Seated::Absent => Err(Refusal::MemberNotGiven),
            },
            Operand::Identity(Holder::Peer) => Err(Refusal::NodeRuleNeedsMemberSpan),
            Operand::ActTime => Ok(self.act_time.clone()),
            Operand::Constant(value) => Ok(value.clone()),
            Operand::Span { holder, start, end, span } => Self::span_of(span.clone(), &self.read(holder.clone(), *start, Self::point(span.clone()))?, &self.read(holder.clone(), *end, Self::point(span.clone()))?),
            Operand::Count(filter) => {
                let counted = self.members()?.iter().filter(|member| filter.takes(member)).count();
                Ok(Value::Fact(FactValue::number(i64::try_from(counted).map_err(|_over| Refusal::CountOverflows)?)))
            }
            Operand::Fold { function, attribute, fact_type, filter } => self.fold(function.clone(), *attribute, fact_type.clone(), filter),
            Operand::Bounds { .. } => Err(Refusal::BoundsMisplaced),
            Operand::Present { holder, attribute } => {
                let facts = self.facts_of(holder.clone())?;
                Ok(Value::Fact(FactValue::yes_no(facts.contains_key(attribute))))
            }
            Operand::Check(rule) => Ok(Value::Fact(FactValue::yes_no(matches!(rule.check(self)?, Outcome::Holds)))),
            Operand::Stated(attribute) => {
                match &self.acts {
                    Acts::Unknown => Err(Refusal::ActNotGiven),
                    Acts::Known { stated, .. } => Ok(Value::Fact(FactValue::yes_no(stated.contains(attribute)))),
                }
            }
            Operand::ActAgent => {
                match &self.acts {
                    Acts::Unknown => Err(Refusal::ActNotGiven),
                    Acts::Known { agent, .. } => Ok(Value::Id(*agent)),
                }
            }
            Operand::AgentOfEarlier { holder, attribute } => {
                let earlier = match &self.acts {
                    Acts::Unknown => return Err(Refusal::ActNotGiven),
                    Acts::Known { earlier, .. } => earlier,
                };
                let unit = self.id_of(holder.clone())?;
                let agent = earlier.get(&(unit, *attribute)).ok_or(Refusal::NoEarlierAct)?;
                Ok(Value::Id(*agent))
            }
            Operand::Holding { holder, measure } => self.holding(holder.clone(), *measure),
        }
    }
}
