//! A secret as the key it signs with.

use super::secret::Secret;
use base::id::Uuid;
use contract::place::KeyIds;
use contract::refusal::Refusal;
use trigger::key::OriginKey;

impl Secret {
    /// The key as it signs for `agent`, a wall's first agent.
    ///
    /// # Errors
    /// The trigger unit's refusal of the secret.
    pub fn signing(&self, agent: Uuid) -> Result<OriginKey, Refusal> {
        let ids = KeyIds::new(self.origin, self.key, agent);
        Ok(OriginKey::new(|named| ids.named(named), self.seed.as_slice())?)
    }
}
