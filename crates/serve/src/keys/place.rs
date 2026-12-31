//! The place route.

use super::answers::PlaceAnswer;
use super::half::Half;
use super::home::Home;
use super::key_of::KeyOf;
use super::place_ask::PlaceAsk;
use super::placed::Placed;
use crate::{Front, Reply};
use contract::refusal::Refusal;
use contract::wire::Asked;
use serde_json::json;

impl Front {
    /// `GET /v1/keys/{key}/place`: where the key signs, proven by the key. The key's wall is the project wall the platform wall's facts
    /// state for its product; the key must be current there, so a key that ended is refused `KeyEnded` and one no product states
    /// `KeyUnknown`.
    pub(crate) async fn place(&self, ask: PlaceAsk) -> Result<Reply, Refusal> {
        let KeyOf { product, target } = self.key_of(ask.key).await?;
        let keys = self.product_keys(product).await?;
        let project = self.wall_keys(&self.opened(keys.project).await?).await?;
        let own = project.named(ask.key)?;
        let environment = self.environment_home(product, &keys, target.clone(), own).await?;
        let placed = Placed { product, target, half: Half::of(own), project: Home { wall: keys.project, agent: own.agent() }, environment };
        let received = ask.proof.received(keys.project, Asked::Place.hash(ask.key)?)?;
        Self::place_proven(&project, ask.key, &received)?;
        Ok(Reply::ok(json!(PlaceAnswer::of(ask.key, &placed)?)))
    }
}
