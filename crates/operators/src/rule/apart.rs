//! The judgement that no two members of a node overlap.

use super::context::Context;
use super::keyed::held;
use super::operand::Operand;
use super::span_type::SpanType;
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::span::{AmountSpan, Ranged, TimeSpan};
use crate::value::Value;

impl Context<'_> {
    /// Every two members of the node hold spans that do not overlap: the rule `member span disjoint peer span` over the whole
    /// node, one function for both span types.
    pub(super) fn apart(&self, member: &Operand) -> Result<Outcome, Refusal> {
        let Operand::Span { start, end, span, .. } = member else {
            return Err(Refusal::NodeRuleNeedsMemberSpan);
        };
        let mut times = Vec::new();
        let mut amounts = Vec::new();
        for each in self.members()? {
            let from = Self::value_of(held(&each.facts, *start)?, Self::point(span.clone()))?;
            let to = Self::value_of(held(&each.facts, *end)?, Self::point(span.clone()))?;
            match Self::span_of(span.clone(), &from, &to)? {
                Value::TimeSpan(held) => times.push(held),
                Value::AmountSpan(held) => amounts.push(held),
                Value::Fact(_) | Value::Id(_) => {
                    return Err(Refusal::NodeRuleNeedsMemberSpan);
                }
            }
        }
        Ok(match span {
            SpanType::Time => TimeSpan::no_two_overlap(&times),
            SpanType::Amount => AmountSpan::no_two_overlap(&amounts),
        })
    }
}
