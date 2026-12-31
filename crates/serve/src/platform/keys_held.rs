//! The read of where a product's keys are held.

use super::attributes::KEYHOLDER;
use super::keys::ProductKeys;
use super::stated::Stated;
use crate::Front;
use base::id::Uuid;
use contract::attributes::{LIVE_WALL, PROJECT_WALL};
use contract::refusal::Refusal;

impl Front {
    /// Where the keys the front made for a product are held: the project wall and the live wall the product states, and the developer its
    /// keeper states. A product whose project the developer founded with their own key has no keeper and holds no key the front made.
    ///
    /// # Errors
    /// `ProductUnknown` when the platform states no project wall of the product; `ProductKeysUnheld` when it has no keeper; the
    /// refusals of reading the facts.
    pub(crate) async fn product_keys(&self, product: Uuid) -> Result<ProductKeys, Refusal> {
        let facts = self.platform_facts(product).await?;
        let project = Stated::of(&facts, PROJECT_WALL).id()?.ok_or(Refusal::ProductUnknown)?;
        let keeper = self.keeper_unit(product).await?.ok_or(Refusal::ProductKeysUnheld)?;
        let holder = Stated::of(&keeper.facts, KEYHOLDER).id()?.ok_or(Refusal::ProductKeysUnheld)?;
        Ok(ProductKeys { project, live: Stated::of(&facts, LIVE_WALL).id()?, holder })
    }
}
