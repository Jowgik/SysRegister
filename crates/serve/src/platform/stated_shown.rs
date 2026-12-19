//! The wire's form of a unit's fact.

use super::stated::Stated;
use contract::wire;
use serde_json::{Value, json};

impl Stated<'_> {
    /// As the wire shows it: `{"stated": base64 of the value's stored bytes}`, as a read shows every fact, or `{"unstated": true}`.
    pub(super) fn shown(self) -> Value {
        match self {
            Self::Value(value) => json!({"stated": wire::base64(&value.encode())}),
            Self::Unstated => json!({"unstated": true}),
        }
    }
}
