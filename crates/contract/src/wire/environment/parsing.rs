//! Reads an environment from its name on the wire.

use crate::refusal::Refusal;
use crate::wire::environment::Environment;
use crate::wire::environment::body::FoundationBody;
use serde::Deserialize;
use serde::de::value::{Error, StrDeserializer};

impl Environment {
    /// The environment a wire name names.
    pub(in crate::wire) fn parse(text: &str) -> Result<Self, Refusal> {
        Self::deserialize(StrDeserializer::<Error>::new(text)).map_err(|_unknown| Refusal::EnvironmentUnknown)
    }

    /// The environment of `POST /v1/walls`.
    ///
    /// # Errors
    /// `EnvironmentUnknown`.
    pub fn requested(body: &FoundationBody) -> Result<Self, Refusal> {
        Self::parse(&body.environment)
    }
}
