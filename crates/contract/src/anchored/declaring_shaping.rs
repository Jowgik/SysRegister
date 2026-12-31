//! Shapes a sealed declaring act as its answer.

use crate::anchored::declaring::{ActionAnswer, ActionFactAnswer, BlockAnswer, DeclaringAnswer, ProofAnswer};
use crate::refusal::Refusal;
use crate::wire::{base64, counted};
use action::Action;
use base::fact::Fact;
use base::id::Uuid;
use base::mark::Read as Marked;
use engine::kind_rules::declaring::Declaring;
use seal::tree::Proof;

impl ActionFactAnswer {
    /// The fact `fact`.
    fn of(fact: &Fact) -> Self {
        Self { attribute: fact.attribute().to_string(), value_type: fact.fact_type().number(), value: base64(&fact.encode()) }
    }
}

impl From<&Action<Marked>> for ActionAnswer {
    /// The action as the wire shows it, with its facts in attribute order.
    fn from(action: &Action<Marked>) -> Self {
        Self {
            id: action.id().to_string(),
            trigger: action.trigger().to_string(),
            node: action.node().to_string(),
            time: action.time(),
            kind: String::from(action.under().name()),
            kind_version: action.under().version(),
            leaf: base64(&action.leaf()),
            facts: action.facts().iter().map(ActionFactAnswer::of).collect(),
        }
    }
}

impl ProofAnswer {
    /// The proof `proof`.
    ///
    /// # Errors
    /// `CountBeyondRange` (the seal's) for a place that does not fit 63 bits.
    pub(crate) fn of(proof: &Proof) -> Result<Self, Refusal> {
        Ok(Self { index: counted(proof.index())?, size: proof.size(), path: proof.path().iter().map(|sibling| base64(sibling)).collect() })
    }
}

impl DeclaringAnswer {
    /// The act `transaction` of `wall` that carried the kind `kind` at `version`, as `declaring` holds it.
    ///
    /// # Errors
    /// `CountBeyondRange` (the seal's) for a proof's place that does not fit 63 bits.
    pub fn of(wall: Uuid, kind: &str, version: i64, transaction: Uuid, declaring: &Declaring) -> Result<Self, Refusal> {
        Ok(Self {
            wall: wall.to_string(),
            kind: String::from(kind),
            version,
            transaction: transaction.to_string(),
            action: ActionAnswer::from(declaring.action()),
            block: BlockAnswer::of(declaring.block()),
            proof: ProofAnswer::of(declaring.proof())?,
            signature: base64(declaring.signature()),
            encoded: base64(&declaring.encode()),
        })
    }
}
