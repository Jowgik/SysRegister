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
        Ok(Signer::new(key, |name| self.named(claim, &name), Custom::claimed(claim))?)
    }

    /// The signer of a command here by `key`, its claim `claim`, under the caller's operation key `operation`: the engine's one
    /// operation identity, independent of the trigger id `claim` and of any framework call id. The key text is held to the custom
    /// key's one check at the signer's door.
    ///
    /// # Errors
    /// The trigger unit's refusal of the custom key (`CustomKeyLength`, `CustomKeyBlank`, `TextHoldsNul`).
    pub fn signer_with_operation_key(&self, key: OriginKey, claim: Uuid, operation: &str) -> Result<Signer, Refusal> {
        Ok(Signer::new(key, |name| self.named(claim, &name), Custom::Key(operation.to_owned()))?)
    }
}
