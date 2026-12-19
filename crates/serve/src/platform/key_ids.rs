//! The read of which keys a product has.

use super::stated::Stated;
use crate::Front;
use crate::deploy::Target;
use base::id::Uuid;
use contract::attributes::PRODUCT;
use contract::refusal::Refusal;

impl Front {
    /// The keys stated for `product`, each an environment and an id, in the order they were stated. Whether a key stands is the wall's own
    /// rows' to say, and is stated nowhere else.
    ///
    /// # Errors
    /// The refusals of reading the platform wall's facts.
    pub(crate) async fn product_key_ids(&self, product: Uuid) -> Result<Vec<(Target, Uuid)>, Refusal> {
        let mut keys = Vec::new();
        for unit in self.units_stating(PRODUCT, product).await? {
            let facts = self.platform_facts(unit).await?;
            for target in [Target::Sandbox, Target::Production] {
                if let Some(key) = Stated::of(&facts, target.key_attribute()).id()? {
                    keys.push((target, key));
                }
            }
        }
        Ok(keys)
    }
}
