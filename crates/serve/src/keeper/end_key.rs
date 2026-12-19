//! The route that ends a key.

use super::key_bodies::KeyAnswer;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use serde_json::json;

impl Front {
    /// `POST /v1/platform/products/{product}/keys/{key}/end`: the key ended on the environment's wall, then on the project wall, whose row
    /// is what the list shows. A key already ended is answered the same.
    pub(crate) async fn end_key(&self, product: Uuid, key: Uuid, developer: Uuid) -> Result<Reply, Refusal> {
        let _alone = self.carried.write().await;
        let keeper = self.keeper_held(product, developer).await?;
        let (of, target) = self.key_of(key).await?;
        if of != product {
            return Err(Refusal::Trigger(trigger::refusal::Refusal::KeyUnknown));
        }
        if let Some(wall) = self.environment_wall(&self.product_keys(product).await?, product, target.clone()).await? {
            self.ended(&self.opened(wall).await?, &keeper, key).await?;
        }
        let project = self.opened(keeper.project()).await?;
        self.ended(&project, &keeper, key).await?;
        let held = self.wall_keys(&project).await?;
        Ok(Reply::ok(json!(KeyAnswer::of(target, held.named(key)?)?)))
    }
}
