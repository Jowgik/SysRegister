//! An operand checked against the facts a kind declares of its node.

use crate::records::Sensitivity;
use crate::refusal::Refusal;
use base::id::Uuid;
use operators::rule::{Holder, Operand};
use std::collections::BTreeMap;

/// Whether the operand is over a node: the facts of the node, the members as a whole, a stated value, the act's time or the node's id.
/// The fact of a unit or of one member is not, and a fact of the node must be one of `attributes`.
pub(super) fn node_described(attributes: &BTreeMap<Uuid, Sensitivity>, operand: &Operand) -> Result<(), Refusal> {
    match operand {
        Operand::Fact { holder: Holder::Node, attribute, .. } if !attributes.contains_key(attribute) => Err(Refusal::AttributeNotInKind),
        Operand::Span { holder: Holder::Node, start, end, .. } if !(attributes.contains_key(start) && attributes.contains_key(end)) => {
            Err(Refusal::AttributeNotInKind)
        }
        Operand::Present { holder: Holder::Node, attribute } | Operand::AgentOfEarlier { holder: Holder::Node, attribute } if !attributes.contains_key(attribute) => {
            Err(Refusal::AttributeNotInKind)
        }
        Operand::Check(rule) => {
            node_described(attributes, rule.left())?;
            node_described(attributes, rule.right())
        }
        Operand::Fact { holder: Holder::Unit | Holder::Member, .. }
        | Operand::Span { holder: Holder::Unit | Holder::Member, .. }
        | Operand::Present { holder: Holder::Unit | Holder::Member, .. }
        | Operand::AgentOfEarlier { holder: Holder::Unit | Holder::Member, .. }
        | Operand::Holding { holder: Holder::Unit | Holder::Member, .. }
        | Operand::Stated(_)
        | Operand::Identity(Holder::Unit | Holder::Member) => Err(Refusal::RuleOutsideNode),
        Operand::Fact { .. }
        | Operand::Span { .. }
        | Operand::Identity(_)
        | Operand::ActTime
        | Operand::Constant(_)
        | Operand::Bounds { .. }
        | Operand::Count(_)
        | Operand::Fold { .. }
        | Operand::Present { .. }
        | Operand::AgentOfEarlier { .. }
        | Operand::Holding { .. }
        | Operand::ActAgent => Ok(()),
    }
}
