//! Reads an environment from its name on the wire.

use crate::refusal::Refusal;
use crate::wire::body::json;
use crate::wire::environment::Environment;
use crate::wire::environment::body::FoundationBody;
use serde_json::Value;

impl Environment {
    /// The environment a wire name names.
    pub(in crate::wire) fn parse(text: &str) -> Result<Self, Refusal> {
        serde_json::from_value(Value::String(text.to_owned())).map_err(|_unknown| Refusal::EnvironmentUnknown)
    }

    /// The environment of `POST /v1/walls`.
    ///
    /// # Errors
    /// `BodyNotJson`; `EnvironmentUnknown`.
    pub fn requested(body: &[u8]) -> Result<Self, Refusal> {
        let parsed: FoundationBody = json(body)?;
        Self::parse(&parsed.environment)
    }
}
