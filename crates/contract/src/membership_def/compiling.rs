//! Makes the body of the membership kind the file writes.

use crate::membership_def::membership_file::{DuplicatesWord, MembershipFile, PairsWord};
use base::id::Uuid;
use unit::access::Access;
use unit::membership::{Membership, Stating};
use unit::records::Sensitivity;
use unit::refusal::Refusal;
use unit::shelf::Body;

impl MembershipFile {
    /// The kind's body as the membership codec writes it: the node's state held in the fact `state` marked `marked`, the node's other
    /// facts `facts`, each with its mark, and `access` as the file states it.
    ///
    /// # Errors
    /// The unit crate's own refusal, whole: `StatesNone`, `StateRepeated`, `StateUnknown` for a rule over a state the kind does not
    /// name, `RuleRepeated`, `RuleMissing` for a pair with no rule, `CountImpossible`, `DesignInconsistent`, `AttributeRepeated`.
    pub fn compile(&self, state: Uuid, marked: Sensitivity, access: Access, facts: &[(Uuid, Sensitivity)]) -> Result<Vec<u8>, Refusal> {
        let node_states: Vec<&str> = self.node_states.iter().map(String::as_str).collect();
        let member_states: Vec<&str> = self.member_states.iter().map(String::as_str).collect();
        let mut stating: Stating = Membership::stating(state, marked, access, &node_states, &member_states, self.direction.direction())?;
        for (attribute, mark) in facts {
            stating = stating.fact(*attribute, mark.clone())?;
        }
        for pair in &self.counts {
            stating = stating.rule(&pair.node_state, &pair.member_state, pair.per_node.count()?, pair.per_member.count()?)?;
        }
        let mut kind = stating.declared()?;
        kind = match self.pairs {
            PairsWord::Any => kind,
            PairsWord::Once => kind.pairs_once(),
        };
        kind = match self.duplicates {
            DuplicatesWord::Allowed => kind,
            DuplicatesWord::Refused => kind.no_duplicate_nodes(),
        };
        let member_kinds: Vec<&str> = self.member_kinds().iter().map(String::as_str).collect();
        kind = kind.of_member_kinds(&member_kinds)?;
        let mut bytes = Vec::new();
        kind.put(&mut bytes);
        Ok(bytes)
    }
}
