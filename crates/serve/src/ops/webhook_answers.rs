//! A wall's webhook endpoints as the webhook routes answer them.

use super::webhook_bodies::{DeliveryAnswer, WebhookAnswer};
use crate::webhooks::Store;
use base::id::Uuid;
use contract::refusal::Refusal;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry as MapEntry;

/// The endpoints `store` registers for `wall`, in the order registered, each with its recorded deliveries.
///
/// # Errors
/// The store's refusal; the refusal of a delivery's time that has no text.
pub(super) async fn webhook_answers(store: &Store, wall: Uuid) -> Result<Vec<WebhookAnswer>, Refusal> {
    let endpoints = store.endpoints(wall).await?;
    let mut deliveries: BTreeMap<Uuid, Vec<DeliveryAnswer>> = BTreeMap::new();
    for delivery in store.deliveries(wall).await? {
        let answer = DeliveryAnswer::try_from(&delivery)?;
        match deliveries.entry(delivery.endpoint()) {
            MapEntry::Vacant(vacant) => {
                let _inserted = vacant.insert(vec![answer]);
            }
            MapEntry::Occupied(mut occupied) => occupied.get_mut().push(answer),
        }
    }
    let mut webhooks = Vec::with_capacity(endpoints.len());
    for endpoint in endpoints {
        let mut listed = Vec::new();
        if let Some(delivered) = deliveries.remove(&endpoint.id()) {
            listed = delivered;
        }
        webhooks.push(WebhookAnswer::of(&endpoint, listed));
    }
    Ok(webhooks)
}
