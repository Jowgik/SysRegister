//! The delete of a product (ADR 0011).

use super::orderer::Orderer;
use super::product_walls::ProductWalls;
use super::standing::Standing;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use serde_json::json;
use std::collections::BTreeMap;

impl Front {
    /// `POST /v1/platform/products/{product}/delete` (ADR 0011): the product closed on the order of its organization's owner. Before any
    /// act, the owner is proven and the keeper's seat is read on every wall of the product, its project, live and sandbox walls, so a
    /// product with a wall the developer founded with their own key is refused and nothing of it changes (founder, 2026-12-15: "A.").
    /// Then the operator's act moves it to closing, naming the developer; the keeper ends every key that stands on each wall, its own last
    /// (founder, 2026-12-15: "ended."), so each key answers `KeyEnded` (JG409); and the operator's act moves it to closed. Its walls stay,
    /// readable. A product its owner stopped is deleted as one in use (ADR 0017, point 1). A product found closing is a delete that stopped,
    /// finished by this one; a product closed is answered the same. The whole is under the write side of `carried`, so every write to the
    /// product's walls is judged before the closing act or after it, and after it is refused `ProductNotActive` (`admit`).
    pub(crate) async fn delete_product(&self, product: Uuid, orderer: Orderer) -> Result<Reply, Refusal> {
        let mut standings = self.carried.write().await;
        let owned = self.ordered_product(product, &orderer).await?;
        let words = orderer.words();
        match owned.standing {
            Standing::Closed => {}
            Standing::Active | Standing::Stopped => {
                let walls = self.product_walls(product, &owned.facts).await?;
                let closing = self.closing(self.keeper_of(product).await?, &walls.every()).await?;
                self.product_moved(&mut standings, product, &walls, Standing::Closing, &format!("closes the product on the order of {words}")).await?;
                self.product_closed(&mut standings, product, &walls, &closing, &words).await?;
            }
            Standing::Closing => {
                let walls = self.product_walls(product, &owned.facts).await?;
                let closing = self.closing(self.keeper_of(product).await?, &walls.every()).await?;
                self.product_closed(&mut standings, product, &walls, &closing, &words).await?;
            }
        }
        Ok(Reply::ok(json!(crate::keeper::DeleteAnswer::closed(product))))
    }

    /// The product, closing, closed: every key of its walls `walls` ended (`keys_closed`), then the operator's act that moves it to closed,
    /// naming who ordered this call, `ordered`: a delete that stopped may be finished by another than who began it.
    ///
    /// # Errors
    /// The refusals of `keys_closed` and of the act.
    async fn product_closed(&self, standings: &mut BTreeMap<Uuid, Standing>, product: Uuid, walls: &ProductWalls, closing: &crate::keeper::Closing, ordered: &str) -> Result<(), Refusal> {
        self.keys_closed(closing).await?;
        self.product_moved(standings, product, walls, Standing::Closed, &format!("the product is closed, every key of its walls ended, on the order of {ordered}")).await
    }
}
