//! The stop of a product by its owner, and its restore (ADR 0017).

use super::order_bodies::StopAnswer;
use super::standing::Standing;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::state::State;
use serde_json::json;

impl Front {
    /// `POST /v1/platform/products/{product}/stop` (ADR 0017, point 1: "Stopped: entered by a close"): the product stopped on the order of
    /// its organization's owner, by one act of the operator that names them. After it every write to the product's walls is refused
    /// `ProductStopped` (`admit`), and nothing is added to the product; its walls and their record stay, and no key is ended, so the act is
    /// undone whole by a restore. A product with a wall the developer founded with their own key is refused before the act, as a delete of
    /// it is: its restore could not end that key. A product stopped already is answered the same. The act is made under the write side of
    /// `carried`, so every write is judged before it or after it.
    pub(crate) async fn stop_product(&self, product: Uuid, developer: Uuid) -> Result<Reply, Refusal> {
        self.started_developer(developer).await?;
        let mut standings = self.carried.write().await;
        let owned = self.owned_product(product, developer).await?;
        match owned.standing {
            Standing::Stopped => {}
            Standing::Active => {
                let walls = self.product_walls(product, &owned.facts).await?;
                let _seated = self.closing(self.keeper_of(product).await?, &walls.every()).await?;
                self.product_moved(&mut standings, product, &walls, Standing::Stopped, &format!("stops the product on the order of its organization's owner, the developer {developer}")).await?;
            }
            Standing::Closing | Standing::Closed => return Err(Refusal::ProductNotActive),
        }
        Ok(Reply::ok(json!(StopAnswer { product: product.to_string(), state: String::from(State::Stopped.text()) })))
    }

    /// `POST /v1/platform/products/{product}/restore` (ADR 0017, point 3: "by the owner or an admin; a restored product gets new keys, its
    /// old keys stay ended"): a stopped product in use again on the order of its organization's owner. The keys of the developer who holds
    /// the product's keys are ended and one of each environment is made (`keys_renewed`), their secrets in this answer and no other; then
    /// the operator's act moves the product to active. A restore that stopped before that act left the product stopped, and the same order
    /// finishes it: the keys nobody was shown are ended before others are made. A product that is not stopped is refused, so an answer
    /// that was lost is made good by a new key (`new_key`), never by a second restore. A product closing or closed is not restored here:
    /// its delete ended every key of its walls, the front's own among them.
    pub(crate) async fn restore_product(&self, product: Uuid, developer: Uuid) -> Result<Reply, Refusal> {
        self.started_developer(developer).await?;
        let mut standings = self.carried.write().await;
        let owned = self.owned_product(product, developer).await?;
        match owned.standing {
            Standing::Stopped => {}
            Standing::Active => return Err(Refusal::ProductNotStopped),
            Standing::Closing | Standing::Closed => return Err(Refusal::ProductNotActive),
        }
        let walls = self.product_walls(product, &owned.facts).await?;
        let seated = self.closing(self.keeper_of(product).await?, &walls.every()).await?;
        let keys = self.keys_renewed(product, &seated).await?;
        self.product_moved(&mut standings, product, &walls, Standing::Active, &format!("restores the product on the order of its organization's owner, the developer {developer}")).await?;
        Ok(Reply::ok(json!({"product": product.to_string(), "state": State::Active.text(), "keys": keys})))
    }
}
