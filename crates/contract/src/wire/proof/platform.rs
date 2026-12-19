//! Reads the portal's proof of a platform request.

use crate::refusal::Refusal;
use crate::wire::body::json;
use crate::wire::platform_hash::request_hash;
use crate::wire::proof::ProofBody;
use base::id::Uuid;
use trigger::claim::Received;

impl ProofBody {
    /// The portal's proof of a platform request, from its `jowgik-proof` header, naming `platform`, the platform wall.
    ///
    /// # Errors
    /// `BodyNotJson`, `NotBase64`; the abstract unit's refusal of an id; `ProofNotSixtyFourBytes`.
    pub fn platform(header: &[u8], platform: Uuid, method: &str, target: &str, body: &[u8]) -> Result<Received, Refusal> {
        let parsed: Self = json(header)?;
        parsed.received(platform, request_hash(method, target, body)?)
    }
}
