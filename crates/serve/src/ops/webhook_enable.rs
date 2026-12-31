//! The route that enables a webhook endpoint again.

use super::webhook_answers::webhook_answers;
use crate::ops::EmptyBody;
use crate::route::{Sent, body};
use crate::webhooks::Unenabled;
use crate::{Front, Reply, platform};
use base::id::Uuid;
use contract::refusal::Refusal;
use serde_json::json;
use trigger::claim::Received;

impl Front {
    /// `POST /v1/walls/{wall}/webhooks/{endpoint}/enable`: an endpoint of the wall enabled again by its developer after 20 failed attempts
    /// in a row disabled it (founder, 2026-12-15: "B, user may enable webhook after fixing"): one enable appended after the deliveries the
    /// store holds of it, and the endpoint answered as the list shows it. An enable of an endpoint that stands enabled changes nothing of
    /// its standing, so the same order sent again answers the same. The product's standing is read under the read side of `carried`, held
    /// across the append, as `apply` holds it across an act.
    ///
    /// # Errors
    /// The proof's refusals; `BodyNotJson` for a body that is not the empty object; the refusal of `room`; `ProductStopped` and
    /// `ProductNotActive`; `WebhookUnknown` for an endpoint the wall does not hold; the store's refusal.
    pub(crate) async fn webhook_enable(&self, wall: Uuid, endpoint: Uuid, received: &Received, body: &Sent<body::WebhookEnable>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, received).await?;
        let EmptyBody::Empty = body.read()?;
        self.room().await?;
        let store = self.webhooks(&opened.environment);
        {
            let standings = self.carried.read().await;
            platform::admit(&standings, wall)?;
            let _enabled = store.enable(wall, endpoint, crate::now_micros()?).await.map_err(|unenabled| match unenabled {
                Unenabled::Unregistered(_endpoint) => Refusal::WebhookUnknown,
                Unenabled::Store(refusal) => Refusal::from(refusal),
            })?;
        }
        let id = endpoint.to_string();
        let answer = webhook_answers(store, wall).await?.into_iter().find(|each| each.id == id).ok_or(Refusal::WebhookUnknown)?;
        Ok(Reply::ok(json!(answer)))
    }
}
