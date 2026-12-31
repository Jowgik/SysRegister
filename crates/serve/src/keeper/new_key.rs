//! The route that makes a new key.

use super::order::NewKey;
use crate::keys::Made;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire;

impl Front {
    /// `POST /v1/platform/products/{product}/keys`: a new secret key of the developer who holds the product's keys, begun on the project
    /// wall and on the environment's wall when it is founded, its secret in this reply and no other. No key the developer holds is needed,
    /// and those that stand keep standing until each is ended. A product closing or closed is refused before anything (ADR 0011).
    pub(crate) async fn new_key(&self, product: Uuid, order: NewKey) -> Result<Reply, Refusal> {
        let _alone = self.carried.write().await;
        let _active = self.active_product(product).await?;
        let keeper = self.keeper_held(product, order.developer).await?;
        self.factor_read(wire::Act::second(order.second_factor, keeper.project(), self.platform.wall())?).await?;
        let made = Made::drawn(&order.target, order.meta)?;
        let half = made.half();
        // Stated on the platform wall first, so there is no standing key the product does not list.
        self.keys_stated(product, &[(order.target.clone(), half.key())]).await?;
        self.begun(&self.opened(keeper.project()).await?, &keeper, std::slice::from_ref(&half)).await?;
        if let Some(wall) = self.environment_wall(&self.product_keys(product).await?, product, &order.target).await? {
            self.begun(&self.opened(wall).await?, &keeper, &[half]).await?;
        }
        Ok(Reply::ok(made.shown(keeper.project())?))
    }
}
