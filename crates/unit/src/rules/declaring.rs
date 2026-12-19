//! The one door a kind declares a rule through.

use crate::records::Sensitivity;
use crate::refusal::Refusal;
use crate::rules::held::Rules;
use crate::rules::node_described::node_described;
use crate::rules::over::Over;
use crate::rules::unit_described::describes;
use base::codec::Part;
use base::id::Uuid;
use operators::rule::{Holder, Operand, Rule};
use std::collections::BTreeMap;

impl Rules {
    /// `rule` added when it is not held already.
    fn admit(&mut self, rule: Rule) -> Result<(), Refusal> {
        let mut key = Vec::new();
        rule.put(&mut key);
        if !self.keys.insert(key) {
            return Err(Refusal::RuleRepeated);
        }
        self.held.push(rule);
        Ok(())
    }

    /// `rule` added to the rules, the facts of the kind being `attributes`: the one door a kind declares a rule through, held to
    /// the check of what the rules are over (`Over`).
    ///
    /// # Errors
    /// Over the unit: `AttributeNotInKind` for a fact of the unit the kind does not describe. Over a node: `RuleOutsideNode` for
    /// the fact of a unit or of one member, `AttributeNotInKind` for a fact of the node the kind does not declare. Over time:
    /// `GuardNotTimed` for a rule that reads no act time. Any: `RuleRepeated` for a rule declared twice.
    pub fn declare(&mut self, attributes: &BTreeMap<Uuid, Sensitivity>, rule: Rule) -> Result<(), Refusal> {
        match self.over {
            Over::Unit => {
                if !describes(attributes, rule.left()) || !describes(attributes, rule.right()) {
                    return Err(Refusal::AttributeNotInKind);
                }
            }
            Over::Node => {
                let over_every_two_members = matches!((rule.left(), rule.right()), (Operand::Span { holder: Holder::Member, .. }, Operand::Span { holder: Holder::Peer, .. }));
                if !over_every_two_members {
                    for operand in [rule.left(), rule.right()] {
                        node_described(attributes, operand)?;
                    }
                }
            }
            Over::Time => {
                if !rule.reads_time() {
                    return Err(Refusal::GuardNotTimed);
                }
            }
        }
        self.admit(rule)
    }
}
