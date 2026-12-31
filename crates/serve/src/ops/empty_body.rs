//! The body of a request that carries nothing but its proof.

use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The body of a route that takes no field: read as a map, since serde reads a struct of no field from an empty array too, and made
/// only when that map is the empty one, so a body that names a field is refused by its reading (`wire::json`, `BodyNotJson`). A
/// field's value is read only to be refused with its field.
#[derive(Debug)]
pub enum EmptyBody {
    /// A body that carries no field.
    Empty,
}

impl EmptyBody {
    /// The body as the contract shows it: an object of no field.
    #[must_use]
    pub fn schema() -> Value {
        json!({})
    }
}

impl<'de> Deserialize<'de> for EmptyBody {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let fields = BTreeMap::<String, Value>::deserialize(deserializer)?;
        if fields.is_empty() { Ok(Self::Empty) } else { Err(serde::de::Error::custom("a body of no field names a field")) }
    }
}
