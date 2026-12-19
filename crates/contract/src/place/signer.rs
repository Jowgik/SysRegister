//! Makes the signer of a command at a place.

use crate::place::signing_place::Place;
use crate::refusal::Refusal;
use base::id::Uuid;
use trigger::claim::{Custom, Signer};
use trigger::key::OriginKey;

impl Place {
    /// The signer of a command here by `key`, its claim `claim`, keyed by the claim's id (`Custom::claimed`).
    ///
    /// # Errors
    /// The trigger unit's refusal of the custom key.
    pub fn signer(&self, key: OriginKey, claim: Uuid) -> Result<Signer, Refusal> {
        Ok(Signer::new(key, |name| self.named(claim, name), Custom::claimed(claim))?)
    }
}
