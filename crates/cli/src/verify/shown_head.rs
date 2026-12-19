//! Prints a published head.

use contract::wire;
use seal::publish::Published;
use serde_json::{Value, json};

/// A published head as the verifier prints it.
pub(super) fn shown(head: &Published) -> Value {
    json!({"wall": head.wall().to_string(), "number": head.sequence(), "head": wire::base64(&head.head())})
}
