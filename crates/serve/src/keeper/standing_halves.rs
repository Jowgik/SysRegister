//! The public halves of a product's standing keys.

use super::stands::stands;
use super::whole::Keeper;
use crate::Front;
use crate::deploy::Target;
use crate::keys::Half;
use contract::refusal::Refusal;

impl Front {
    /// The public halves of the product's keys of `target` that stand on its project wall.
    pub(crate) async fn standing_halves(&self, keeper: &Keeper, target: Target) -> Result<Vec<Half>, Refusal> {
        let project = self.wall_keys(&self.opened(keeper.project()).await?).await?;
        let mut halves = Vec::new();
        for (of, key) in self.product_key_ids(keeper.product()).await? {
            if of == target && project.holds(key) {
                let held = project.named(key)?;
                if stands(held) {
                    halves.push(Half::of(held));
                }
            }
        }
        Ok(halves)
    }
}
