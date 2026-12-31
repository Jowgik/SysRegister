//! The wall of a product's environment.

use crate::Front;
use crate::deploy::Target;
use crate::platform::ProductKeys;
use base::id::Uuid;
use contract::refusal::Refusal;

impl Front {
    /// The wall of `target`'s environment of `product`: its live wall, or the latest sandbox wall of the developer who holds the keys.
    /// None until that wall is founded.
    ///
    /// # Errors
    /// The refusals of reading the platform wall's facts.
    pub(crate) async fn environment_wall(&self, keys: &ProductKeys, product: Uuid, target: &Target) -> Result<Option<Uuid>, Refusal> {
        match target {
            Target::Production => Ok(keys.live),
            Target::Sandbox => self.sandbox_wall_of(product, keys.holder).await,
        }
    }
}
