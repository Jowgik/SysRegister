//! Finds a fact of the kind by the name a rule gives it.

use crate::definitions::Fault;
use crate::definitions::fact_file::FactFile;
use crate::names::Names;
use base::fact::FactType;
use base::id::Uuid;
use std::collections::BTreeMap;

/// The facts a kind lists, each name keyed once to its type: what a rule's operands are read against, by key, never by a search.
#[must_use]
pub fn listed(facts: &[FactFile]) -> BTreeMap<&str, FactType> {
    facts.iter().map(|fact| (fact.name.as_str(), fact.limits.fact_type())).collect()
}

/// The attribute and the type of the fact of the kind named `name`, read by key from the kind's facts `facts` (`listed`).
///
/// # Errors
/// `RuleFactUnknown` when the kind lists no fact of that name; the naming's own fault for a malformed name.
pub(super) fn held(facts: &BTreeMap<&str, FactType>, names: &Names, name: &str) -> Result<(Uuid, FactType), Fault> {
    let fact_type = facts.get(name).cloned().ok_or(Fault::RuleFactUnknown)?;
    Ok((names.attribute(name).map_err(|refused| refused.fault())?, fact_type))
}
