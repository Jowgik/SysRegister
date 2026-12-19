//! Is one line of the webhook store.

use crate::webhook::address::Address;
use crate::webhook::delivered::Delivered;
use base::id::{self, Uuid};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// One line of the webhook store: an endpoint registered for a wall, or one delivery's outcome for an endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum WebhookLine {
    /// An endpoint registered for a wall.
    Endpoint {
        /// The wall whose acts the endpoint is told of.
        #[serde(with = "id_text")]
        wall: Uuid,
        /// The endpoint's id.
        #[serde(with = "id_text")]
        id: Uuid,
        /// The address deliveries are posted to, written as its text and read back only through `Address::parse`.
        #[serde(with = "address_text")]
        url: Address,
        /// The id of the webhook key that signs the endpoint's deliveries.
        #[serde(with = "id_text")]
        signing_key_id: Uuid,
    },
    /// One delivery's outcome for an endpoint.
    Delivery {
        /// The wall the delivered act is of.
        #[serde(with = "id_text")]
        wall: Uuid,
        /// The endpoint delivered to.
        #[serde(with = "id_text")]
        endpoint: Uuid,
        /// The delivery's time: microseconds since the epoch, UTC.
        at: i64,
        /// What came of it.
        outcome: Delivered,
        /// The endpoint's HTTP status for the last attempt, none when no answer came.
        http_status: Option<u16>,
        /// How many attempts the delivery took.
        attempts: u32,
    },
}

/// An endpoint's address written as its text and read back only when `Address::parse` takes it, so a stored line whose address the
/// rule refuses is refused when it is read, never passed on as text.
mod address_text {
    use super::{Address, Deserialize, Deserializer, Serializer};

    pub(super) fn serialize<S: Serializer>(held: &Address, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(held.as_str())
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Address, D::Error> {
        let text = String::deserialize(from)?;
        Address::parse(&text).map_err(|refused| serde::de::Error::custom(format!("{text} is no webhook address: {}", refused.word())))
    }
}

/// An id written as its text and read back only when it is a version-7 id.
mod id_text {
    use super::{Deserialize, Deserializer, Serializer, Uuid, id};

    pub(super) fn serialize<S: Serializer>(held: &Uuid, to: S) -> Result<S::Ok, S::Error> {
        to.collect_str(held)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Uuid, D::Error> {
        let text = String::deserialize(from)?;
        id::parse(&text).map_err(|refusal| serde::de::Error::custom(format!("{text} is no version-7 id: {refusal:?}")))
    }
}
