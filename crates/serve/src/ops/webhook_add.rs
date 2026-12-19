//! The route that adds a webhook endpoint.

use super::webhook_bodies::{WebhookAnswer, WebhookBody};
use crate::{Front, Reply};
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::webhook;
use crate::webhooks::EndpointRecord;
use contract::wire;
use serde_json::json;
use trigger::claim::Received;

impl Front {
    /// `POST /v1/walls/{wall}/webhooks`: an endpoint added to the wall, its signing key id made now. Its address is parsed once into
    /// `webhook::Address` before anything is written, so an address that is not public https is refused JG1579 and never registered
    /// (founder, 2026-12-17: "fix the security hole too").
    pub(crate) async fn webhook_add(&self, wall: Uuid, received: Received, body: &[u8]) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, &received).await?;
        let asked: WebhookBody = wire::json(body)?;
        let address = webhook::Address::parse(&asked.url)?;
        let id = id::issue();
        let signing_key_id = id::issue();
        self.webhooks(&opened.environment).register(&EndpointRecord::new(wall, id, String::from(address.as_str()), signing_key_id)).await?;
        Ok(Reply::ok(json!(WebhookAnswer { id: id.to_string(), url: String::from(address.as_str()), signing_key_id: signing_key_id.to_string(), deliveries: Vec::new() })))
    }
}
