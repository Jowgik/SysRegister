//! Reads the request that founds a wall.

use crate::refusal::Refusal;
use crate::wire::body::json;
use crate::wire::environment::Environment;
use crate::wire::founding::Founding;
use crate::wire::founding_asked::FoundingAsked;
use crate::wire::founding_asked::body::FoundingBody;
use crate::wire::founding_asked::named::Named;

impl FoundingAsked {
    /// The founding request of `POST /v1/walls/{wall}/founding`: the route's one parser.
    ///
    /// # Errors
    /// `BodyNotJson`, `NotBase64`; the engine's refusal of the command's bytes; the abstract unit's of an id; `PublicKeyInvalid`;
    /// `EnvironmentUnknown` for an environment that is neither sandbox nor live.
    pub fn parse(body: &[u8]) -> Result<Self, Refusal> {
        let parsed: FoundingBody = json(body)?;
        let environment = match parsed.environment.as_deref() {
            Some(text) => Named::Issued(Environment::parse(text)?),
            None => Named::Unnamed,
        };
        Ok(Self { founding: Founding::of_key(&parsed.command, &parsed.key)?, environment })
    }
}
