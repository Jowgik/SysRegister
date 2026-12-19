//! The route that lists a wall's webhook endpoints.

use super::webhook_bodies::{DeliveryAnswer, WebhookAnswer, WebhooksAnswer};
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use serde_json::json;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry as MapEntry;
use trigger::claim::Received;

impl Front {
    /// `GET /v1/walls/{wall}/webhooks`: the wall's endpoints with their recorded deliveries, read from the webhook store of the wall's
    /// environment (`crate::webhooks::Store`).
    pub(crate) async fn webhooks_list(&self, wall: Uuid, received: Received) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, &received).await?;
        let store = self.webhooks(&opened.environment);
        let endpoints = store.endpoints(wall).await?;
        let mut deliveries: BTreeMap<Uuid, Vec<DeliveryAnswer>> = BTreeMap::new();
        for delivery in store.deliveries(wall).await? {
            let answer = DeliveryAnswer {
                at: contract::answer::utc_text(delivery.at())?,
                outcome: String::from(delivery.outcome().word()),
                http_status: delivery.http_status().map(i64::from),
                attempts: i64::from(delivery.attempts()),
            };
            match deliveries.entry(delivery.endpoint()) {
                MapEntry::Vacant(vacant) => {
                    let _inserted = vacant.insert(vec![answer]);
                }
                MapEntry::Occupied(mut occupied) => occupied.get_mut().push(answer),
            }
        }
        let mut webhooks = Vec::with_capacity(endpoints.len());
        for endpoint in endpoints {
            let mut hook = WebhookAnswer { id: endpoint.id().to_string(), url: String::from(endpoint.url()), signing_key_id: endpoint.signing_key_id().to_string(), deliveries: Vec::new() };
            if let Some(listed) = deliveries.remove(&endpoint.id()) {
                hook.deliveries = listed;
            }
            webhooks.push(hook);
        }
        Ok(Reply::ok(json!(WebhooksAnswer { webhooks })))
    }
}
