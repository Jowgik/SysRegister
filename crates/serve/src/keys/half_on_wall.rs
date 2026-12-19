//! A key's public half as the public key a wall holds.

use super::half::Half;
use base::id::Uuid;
use contract::place::KeyIds;
use contract::refusal::Refusal;
use trigger::key::PublicKey;

impl Half {
    /// The public key as a wall whose first agent is `agent` holds it.
    pub(crate) fn on(self, agent: Uuid) -> Result<PublicKey, Refusal> {
        let ids = KeyIds::new(self.origin, self.key, agent);
        Ok(PublicKey::parse(|named| ids.named(named), &self.public)?)
    }
}
