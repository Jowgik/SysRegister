//! An erasure on the wire.

use crate::body::refusal::Refusal;
use crate::refusal::Refusal as EngineRefusal;
use base::id;
use serde::Deserialize;

/// An erasure: the unit and the facts whose values' keys are destroyed once the act is in the record, at least one.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErasureBody {
    unit: String,
    facts: Vec<String>,
}

impl ErasureBody {
    /// The erasure, through the key service's one maker of an erasure, which takes its first fact apart from the rest.
    ///
    /// # Errors
    /// `ErasureNamesNoFact` for an erasure that names no fact; the abstract unit's refusal of an id.
    pub(super) fn erasure(&self) -> Result<crate::keys::Erasure, EngineRefusal> {
        let (first, rest) = self.facts.split_first().ok_or(Refusal::ErasureNamesNoFact)?;
        let rest = rest.iter().map(|fact| id::parse(fact)).collect::<Result<Vec<_>, _>>()?;
        Ok(crate::keys::Erasure::of(id::parse(&self.unit)?, id::parse(first)?, rest))
    }
}
