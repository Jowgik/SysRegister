//! The check that a developer holds a product's keys.

use super::whole::Keeper;
use crate::Front;
use base::id::Uuid;
use contract::refusal::Refusal;

impl Front {
    /// The keeper of `product` when `developer` holds its keys.
    ///
    /// # Errors
    /// `ProductUnknown`; `ProductKeysUnheld` when the front made no keys of the product or another developer holds them.
    pub(super) async fn keeper_held(&self, product: Uuid, developer: Uuid) -> Result<Keeper, Refusal> {
        let _keys = self.product_keys(product).await?;
        match self.keeper_of(product).await? {
            Some(keeper) if keeper.holder() == developer => Ok(keeper),
            Some(_another_developers) => Err(Refusal::ProductKeysUnheld),
            None => Err(Refusal::ProductKeysUnheld),
        }
    }
}
