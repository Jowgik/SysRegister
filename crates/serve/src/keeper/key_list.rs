//! The route that lists a product's keys.

use super::key_bodies::{KeyAnswer, KeysAnswer};
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use serde_json::json;
use trigger::key::KeySet;

impl Front {
    /// `GET /v1/platform/products/{product}/keys`: every key of the product its project wall holds, standing or ended, as that wall's rows
    /// say. A key whose making stopped before it was begun is on no wall and is not listed.
    pub(crate) async fn keys_of(&self, product: Uuid) -> Result<Reply, Refusal> {
        let project: KeySet = self.wall_keys(&self.opened(self.product_keys(product).await?.project).await?).await?;
        let mut keys = Vec::new();
        for (target, key) in self.product_key_ids(product).await? {
            if project.holds(key) {
                keys.push(KeyAnswer::of(&target, project.named(key)?)?);
            }
        }
        Ok(Reply::ok(json!(KeysAnswer { product: product.to_string(), keys })))
    }
}
