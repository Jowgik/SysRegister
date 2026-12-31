//! The route that lists a wall's webhook endpoints.

use super::webhook_answers::webhook_answers;
use super::webhook_bodies::WebhooksAnswer;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use serde_json::json;
use trigger::claim::Received;

impl Front {
    /// `GET /v1/walls/{wall}/webhooks`: the wall's endpoints with their recorded deliveries, read from the webhook store of the wall's
    /// environment (`crate::webhooks::Store`).
    pub(crate) async fn webhooks_list(&self, wall: Uuid, received: &Received) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, received).await?;
        let webhooks = webhook_answers(self.webhooks(&opened.environment), wall).await?;
        Ok(Reply::ok(json!(WebhooksAnswer { webhooks })))
    }
}
