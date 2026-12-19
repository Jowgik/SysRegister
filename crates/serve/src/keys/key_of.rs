//! The product a key is of, as the platform wall states it.

use crate::Front;
use crate::deploy::Target;
use base::id::Uuid;
use contract::refusal::Refusal;

impl Front {
    /// The product `key` is a key of and the environment it is the key of, as the platform wall's Key units state them. Nothing but
    /// those facts says which key is whose.
    ///
    /// # Errors
    /// `KeyUnknown` for a key no Key unit states.
    pub(crate) async fn key_of(&self, key: Uuid) -> Result<(Uuid, Target), Refusal> {
        for target in [Target::Sandbox, Target::Production] {
            if let Some(unit) = self.units_stating(target.key_attribute(), key).await?.into_iter().next() {
                return Ok((self.key_product(unit).await?, target));
            }
        }
        Err(Refusal::Trigger(trigger::refusal::Refusal::KeyUnknown))
    }
}
