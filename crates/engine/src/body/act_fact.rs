//! A fact about a trigger, an action or a transaction on the wire.

use crate::body::value::ValueBody;
use crate::command::act_fact::ActFact;
use crate::refusal::Refusal as EngineRefusal;
use base::id;
use serde::Deserialize;

/// A fact about a trigger, an action or a transaction: an attribute and a value.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActFactBody {
    pub(super) attribute: String,
    pub(super) value: ValueBody,
}

impl ActFactBody {
    /// The fact asked.
    pub(super) fn ask(&self) -> Result<ActFact, EngineRefusal> {
        Ok(ActFact::new(id::parse(&self.attribute)?, self.value.value()?))
    }
}
