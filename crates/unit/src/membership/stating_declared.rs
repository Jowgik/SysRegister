//! A stated membership kind judged whole.

use crate::membership::duplicates::Duplicates;
use crate::membership::kind::Membership;
use crate::membership::member_kinds::MemberKinds;
use crate::membership::pairs::Pairs;
use crate::membership::stating::Stating;
use crate::refusal::Refusal;
use crate::shelf::Body;

impl Stating {
    /// The kind, when every pair of a node state and a member state has its rule and no pair has one side requiring at least one
    /// what the other side allows at most none of. This is the one door a Membership is made through, and the decode of a stored
    /// kind goes through it too.
    ///
    /// # Errors
    /// `RuleMissing` for a pair with none: no side of any state is left to a default. `DesignInconsistent` for a pair of states
    /// whose node side requires at least 1 and whose member side allows at most 0, or the reverse.
    pub fn declared(self) -> Result<Membership, Refusal> {
        let complete = self.node_states.iter().all(|node| self.member_states.iter().all(|member| self.rules.contains_key(&(node.clone(), member.clone()))));
        if !complete {
            return Err(Refusal::RuleMissing);
        }
        let whole = Membership { node_states: self.node_states, member_states: self.member_states, rules: self.rules, pairs: Pairs::Any, duplicates: Duplicates::Allowed, direction: self.direction, state: self.state, facts: self.facts, node_rules: self.node_rules, access: self.access, member_kinds: MemberKinds::Undeclared };
        whole.satisfiable()?;
        Ok(whole)
    }
}
