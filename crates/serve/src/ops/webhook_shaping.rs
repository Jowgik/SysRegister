//! Shapes a webhook endpoint and its deliveries from the rows the store keeps.

use super::webhook_bodies::{DeliveryAnswer, WebhookAnswer};
use crate::webhooks::{DeliveryRecord, EndpointRecord};
use contract::refusal::Refusal;

impl TryFrom<&DeliveryRecord> for DeliveryAnswer {
    type Error = Refusal;

    /// The delivery as the wire shows it; the refusal of a time that has no text.
    fn try_from(delivery: &DeliveryRecord) -> Result<Self, Refusal> {
        Ok(Self {
            at: contract::answer::utc_text(delivery.at())?,
            outcome: String::from(delivery.outcome().word()),
            http_status: delivery.http_status().map(i64::from),
            attempts: i64::from(delivery.attempts()),
        })
    }
}

impl WebhookAnswer {
    /// The endpoint `endpoint` as the wire shows it, with its `deliveries`.
    pub(super) fn of(endpoint: &EndpointRecord, deliveries: Vec<DeliveryAnswer>) -> Self {
        Self { id: endpoint.id().to_string(), url: String::from(endpoint.url()), signing_key_id: endpoint.signing_key_id().to_string(), deliveries }
    }
}
