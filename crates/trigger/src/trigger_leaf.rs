//! The leaf of a trigger.

use crate::claim::Claim;
use crate::refusal::Refusal;
use crate::source::Source;
use crate::trigger_unit::Trigger;
use base::fact::Fact;
use base::id::Uuid;
use base::leaf::{Domain, Field};
use record::start::Under;

impl Trigger {
    /// The one formula of the trigger's leaf: every field in a fixed order, the source (the proof, or the cause), the transaction
    /// that wrote it, the kind and version it is realized under, the count of facts, then every fact's fields in attribute order.
    pub(crate) fn leaf_of(claim: &Claim, source: &Source, time: i64, transaction: Uuid, under: &Under, facts: &[Fact]) -> Result<[u8; 32], Refusal> {
        let mut fields = claim.fields().to_vec();
        fields.push(Field::Time(time));
        fields.extend(source.fields());
        fields.push(Field::Id(transaction));
        fields.extend(under.fields());
        fields.push(Field::count(facts.len())?);
        for fact in facts {
            fields.extend(fact.fields());
        }
        Ok(Domain::Trigger.leaf(&fields)?)
    }
}
