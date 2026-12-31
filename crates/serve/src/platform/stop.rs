//! The stop of a product by its owner or by the platform's administration, and its restore (ADR 0017).

use super::order_bodies::StopAnswer;
use super::orderer::{OrderedProduct, Orderer};
use super::standing::Standing;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::state::State;
use serde_json::json;

impl Front {
    /// `POST /v1/platform/products/{product}/stop` and `POST /v1/platform/products/{product}/admin/stop` (ADR 0017, point 1: "Stopped:
    /// entered by a close, a delete, an admin's order or a policy violation"): the product stopped on the order of `orderer`, its
    /// organization's owner or the platform's administration, by one act of the operator that names them. After it every write to the
    /// product's walls is refused `ProductStopped` (`admit`), and nothing is added to the product; its walls and their record stay, and no
    /// key is ended, so the act is undone whole by a restore. A product with a wall the developer founded with their own key is refused
    /// before the act, as a delete of it is: its restore could not end that key. A product stopped already is answered the same. The act
    /// is made under the write side of `carried`, so every write is judged before it or after it.
    pub(crate) async fn stop_product(&self, product: Uuid, orderer: Orderer) -> Result<Reply, Refusal> {
        let mut standings = self.carried.write().await;
        let OrderedProduct { facts, standing } = self.ordered_product(product, &orderer).await?;
        match standing {
            Standing::Stopped => {}
            Standing::Active => {
                let walls = self.product_walls(product, &facts).await?;
                let _seated = self.closing(self.keeper_of(product).await?, &walls.every()).await?;
                self.product_moved(&mut standings, product, &walls, Standing::Stopped, &format!("stops the product on the order of {}", orderer.words())).await?;
            }
            Standing::Closing | Standing::Closed => return Err(Refusal::ProductNotActive),
        }
        Ok(Reply::ok(json!(StopAnswer { product: product.to_string(), state: String::from(State::Stopped.text()) })))
    }

    /// `POST /v1/platform/products/{product}/restore` and `POST /v1/platform/products/{product}/admin/restore` (ADR 0017, point 3: "by the
    /// owner or an admin; a restored product gets new keys, its old keys stay ended"): a stopped product in use again on the order of
    /// `orderer`. The keys of the developer who holds the product's keys are ended and one of each environment is made (`keys_renewed`),
    /// their secrets in this answer and no other; then the operator's act, naming who ordered, moves the product to active. A restore that
    /// stopped before that act left the product stopped, and the same order finishes it: the keys nobody was shown are ended before others
    /// are made. A product that is not stopped is refused, so an answer that was lost is made good by a new key (`new_key`), never by a
    /// second restore. A product closing or closed, whose delete ended every developer key and the keeper's, is restored after its delete
    /// (`renewed_after_delete`): the platform administration agent of each wall begins the keeper's new key, and the keeper the developer's
    /// new keys.
    pub(crate) async fn restore_product(&self, product: Uuid, orderer: Orderer) -> Result<Reply, Refusal> {
        let mut standings = self.carried.write().await;
        let OrderedProduct { facts, standing } = self.ordered_product(product, &orderer).await?;
        let walls = self.product_walls(product, &facts).await?;
        let keys = match standing {
            Standing::Stopped => {
                let seated = self.closing(self.keeper_of(product).await?, &walls.every()).await?;
                self.keys_renewed(product, &seated).await?
            }
            Standing::Active => return Err(Refusal::ProductNotStopped),
            Standing::Closing | Standing::Closed => self.renewed_after_delete(product, &facts, &walls, &orderer).await?,
        };
        self.product_moved(&mut standings, product, &walls, Standing::Active, &format!("restores the product on the order of {}", orderer.words())).await?;
        Ok(Reply::ok(json!({"product": product.to_string(), "state": State::Active.text(), "keys": keys})))
    }
}
