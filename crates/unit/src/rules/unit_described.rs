//! An operand checked against the facts a kind describes of its unit.

use crate::records::Sensitivity;
use base::id::Uuid;
use operators::rule::{Holder, Operand};
use std::collections::BTreeMap;

/// Whether every fact of the unit the operand reads is one of `attributes`.
pub(super) fn describes(attributes: &BTreeMap<Uuid, Sensitivity>, operand: &Operand) -> bool {
    match operand {
        Operand::Fact { holder: Holder::Unit, attribute, .. } => attributes.contains_key(attribute),
        Operand::Span { holder: Holder::Unit, start, end, .. } => attributes.contains_key(start) && attributes.contains_key(end),
        Operand::Present { holder: Holder::Unit, attribute } | Operand::AgentOfEarlier { holder: Holder::Unit, attribute } | Operand::Stated(attribute) => {
            attributes.contains_key(attribute)
        }
        Operand::Check(rule) => describes(attributes, rule.left()) && describes(attributes, rule.right()),
        Operand::Fact { holder: Holder::Node | Holder::Peer, .. }
        | Operand::Span { holder: Holder::Node | Holder::Peer, .. }
        | Operand::Present { holder: Holder::Node | Holder::Peer, .. }
        | Operand::AgentOfEarlier { holder: Holder::Node | Holder::Peer, .. }
        | Operand::Count(_)
        | Operand::Fold { .. } => false,
        Operand::Present { holder: Holder::Member, .. }
        | Operand::AgentOfEarlier { holder: Holder::Member, .. }
        | Operand::ActAgent
        | Operand::Holding { .. } => true,
        Operand::Fact { holder: Holder::Member, .. }
        | Operand::Span { holder: Holder::Member, .. }
        | Operand::Identity(_)
        | Operand::ActTime
        | Operand::Constant(_)
        | Operand::Bounds { .. } => true,
    }
}
