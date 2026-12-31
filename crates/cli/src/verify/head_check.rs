//! Checks a signed head.

use crate::verify::shown_head::shown;
use seal::publish::Published;
use serde_json::{Value, json};

/// `verify head`: what is printed of a head once it holds: `published`, which only the check of its signature by the sealer's key gives.
#[must_use]
pub fn head(published: &Published) -> Value {
    json!({"check": "head", "published": shown(published)})
}
