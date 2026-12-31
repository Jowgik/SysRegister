//! The end of the keys a stopped creation of an earlier release made.

use super::whole::Keeper;
use crate::Front;
use contract::refusal::Refusal;

impl Front {
    /// The keys an earlier call of this product's creation made, on an engine released before 2026-12-29, and that stopped before its
    /// answer: nobody was shown them, so each that stands on the project wall is ended. No founding makes a key since.
    pub(crate) async fn unshown_ended(&self, keeper: &Keeper) -> Result<(), Refusal> {
        let opened = self.opened(keeper.project()).await?;
        for (_target, key) in self.product_key_ids(keeper.product()).await? {
            self.ended(&opened, keeper, key).await?;
        }
        Ok(())
    }
}
