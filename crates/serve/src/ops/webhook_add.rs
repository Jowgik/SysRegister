//! The route that adds a webhook endpoint.

use super::webhook_bodies::WebhookAnswer;
use crate::route::{Sent, body};
use crate::{Front, Reply};
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::webhook;
use crate::webhooks::EndpointRecord;
use serde_json::json;
use std::collections::BTreeSet;
use trigger::claim::Received;

impl Front {
    /// `POST /v1/walls/{wall}/webhooks`: an endpoint added to the wall, its signing key id made now. Its address is parsed once into
    /// `webhook::Address` before anything is written, so an address that is not public https is refused JG1579 and never registered
    /// (founder, 2026-12-17: "fix the security hole too"). The key is begun on the wall by the wall's platform administration agent before
    /// the endpoint is registered (`webhook_keys_begun`; founder, 2026-12-22: "ok."), so no endpoint added here names a key the wall does
    /// not hold; the keys of the wall's earlier endpoints that it does not hold are begun with it.
    ///
    /// # Errors
    /// The proof's refusals; `BodyNotJson`; `WebhookAddress`; the refusals of `room` and of `webhook_keys_begun`, `HeadUnknown` among
    /// them for a product's first endpoint until the sealer has signed the kind's declaration; the store's refusal.
    pub(crate) async fn webhook_add(&self, wall: Uuid, received: &Received, body: &Sent<body::WebhookAdd>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, received).await?;
        let asked = body.read()?;
        let address = webhook::Address::parse(&asked.url)?;
        let id = id::issue();
        let signing_key_id = id::issue();
        self.room().await?;
        let store = self.webhooks(&opened.environment);
        let mut keys: BTreeSet<Uuid> = store.endpoints(wall).await?.iter().map(EndpointRecord::signing_key_id).collect();
        let _new = keys.insert(signing_key_id);
        self.webhook_keys_begun(&opened, &keys).await?;
        let endpoint = EndpointRecord::new(wall, id, String::from(address.as_str()), signing_key_id);
        store.register(&endpoint).await?;
        Ok(Reply::ok(json!(WebhookAnswer::of(&endpoint, Vec::new()))))
    }
}
