//! What a request is replied with: a status over its JSON.

use hyper::StatusCode;
use serde_json::Value;

/// A reply: its status and its JSON.
#[derive(Debug)]
pub struct Reply {
    pub(crate) status: StatusCode,
    pub(crate) body: Value,
}

impl Reply {
    /// A reply of 200 with `body`.
    pub(crate) const fn ok(body: Value) -> Self {
        Self { status: StatusCode::OK, body }
    }
}
