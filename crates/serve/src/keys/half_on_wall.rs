//! A key's public half as the public key a wall holds.

use super::half::Half;
use contract::place::KeyIds;
use contract::refusal::Refusal;
use trigger::key::PublicKey;

impl Half {
    /// The public key as the wall holds it, under the agent the key signs as: its own agent for a key begun after keys carried
    /// metadata, and the wall's first agent for a key begun before (whose `agent` is that first agent).
    pub(crate) fn on(self) -> Result<PublicKey, Refusal> {
        let ids = KeyIds::new(self.origin, self.key, self.agent);
        Ok(PublicKey::parse(|named| ids.named(named), &self.public)?)
    }
}
