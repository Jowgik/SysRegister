//! A stated membership kind grown by what a developer declares.

use crate::membership::count::Count;
use crate::membership::stating::Stating;
use crate::records::Sensitivity;
use crate::refusal::Refusal;
use base::id::Uuid;
use operators::rule::Rule;

impl Stating {
    /// The kind declares `rule` over a node and its members: its operands are the facts of the node (declared by `fact`), the count,
    /// sum, minimum or maximum of a fact over the members the rule's filter takes (by member kind and state), a stated value or the
    /// act's time. It is judged by `Membership::judged` wherever a node changes.
    ///
    /// # Errors
    /// `RuleOutsideNode` for a fact of a unit or of one member, `AttributeNotInKind` for a fact of the node not declared,
    /// `RuleRepeated` for the same rule twice.
    pub fn ruled(mut self, rule: Rule) -> Result<Self, Refusal> {
        self.node_rules.declare(&self.facts, rule)?;
        Ok(self)
    }

    /// The kind's node holds a fact of `attribute`, marked `mark`: every fact a node holds is declared, sensitive or not ("facts
    /// are kinds"; design.md section 3: a structural node holds "declared facts"). A node holds no value and no relation fact.
    ///
    /// # Errors
    /// `AttributeRepeated` when the kind declares it already.
    pub fn fact(mut self, attribute: Uuid, mark: Sensitivity) -> Result<Self, Refusal> {
        if self.facts.contains_key(&attribute) {
            return Err(Refusal::AttributeRepeated);
        }
        let _none_before = self.facts.insert(attribute, mark);
        Ok(self)
    }

    /// The rule for members in `member_state` of nodes in `node_state`: `per_node` is how many such members a node holds and
    /// `per_member` is how many such nodes a member is in.
    ///
    /// # Errors
    /// `StateUnknown` for a state the kind does not name, `RuleRepeated` for a pair given twice.
    pub fn rule(mut self, node_state: &str, member_state: &str, per_node: Count, per_member: Count) -> Result<Self, Refusal> {
        if !self.node_states.contains(node_state) || !self.member_states.contains(member_state) {
            return Err(Refusal::StateUnknown);
        }
        let key = (node_state.to_owned(), member_state.to_owned());
        if self.rules.contains_key(&key) {
            return Err(Refusal::RuleRepeated);
        }
        let _none_before = self.rules.insert(key, (per_node, per_member));
        Ok(self)
    }
}
