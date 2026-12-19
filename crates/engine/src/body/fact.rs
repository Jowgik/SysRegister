//! A fact about a unit or a node on the wire.

use crate::body::stance::StanceBody;
use crate::body::value::ValueBody;
use crate::command::fact_ask::FactAsk;
use crate::refusal::Refusal as EngineRefusal;
use base::id;
use serde::Deserialize;

/// A fact about a unit or a node: an attribute, a value and whether it is asserted or taken back.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FactBody {
    attribute: String,
    value: ValueBody,
    stance: StanceBody,
}

impl FactBody {
    /// The fact asked.
    pub(super) fn ask(&self) -> Result<FactAsk, EngineRefusal> {
        Ok(FactAsk::new(id::parse(&self.attribute)?, self.value.value()?, self.stance.stance()))
    }
}
