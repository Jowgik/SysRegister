//! Facts read by their key.

use crate::refusal::Refusal;
use base::fact::Fact;
use base::id::Uuid;
use std::collections::BTreeMap;

/// The facts keyed by their attribute: the one place a context's facts are keyed. An atom's facts are in order, each attribute
/// once (`Fact::in_order`), so no fact is lost.
pub(super) fn keyed(facts: &[Fact]) -> BTreeMap<Uuid, &Fact> {
    facts.iter().map(|fact| (fact.attribute(), fact)).collect()
}

/// The fact of `attribute` among `facts`, read by its key.
pub(super) fn held<'f>(facts: &BTreeMap<Uuid, &'f Fact>, attribute: Uuid) -> Result<&'f Fact, Refusal> {
    facts.get(&attribute).copied().ok_or(Refusal::FactMissing)
}
