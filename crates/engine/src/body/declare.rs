//! A declaration of an act on the wire.

use crate::body::limits::LimitsBody;
use crate::declaration::fact::FactDeclaration;
use crate::refusal::Refusal as EngineRefusal;
use base::fact::Need;
use serde::Deserialize;

/// An attribute declared with its limits, and whether a start must state it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FactDeclarationBody {
    attribute: String,
    limits: LimitsBody,
    required: bool,
}

impl FactDeclarationBody {
    /// The declaration, through the one parser of an attribute and its limits.
    pub(super) fn declaration(&self) -> Result<FactDeclaration, EngineRefusal> {
        let need = if self.required { Need::Required } else { Need::Optional };
        Ok(FactDeclaration::parse(&self.attribute, &self.limits.stated().needing(need))?)
    }
}

/// What an act declares: a fact attribute or a measure.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeclareBody {
    Fact(FactDeclarationBody),
    Measure(String),
}
