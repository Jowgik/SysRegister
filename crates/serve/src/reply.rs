//! What a request is replied with: how it was answered over its JSON.

use contract::refusal::Answered;
use serde_json::Value;
use std::fmt;

/// A reply: how the request was answered, which gives its status, and its JSON. The JSON is in no `Debug`: the reply that makes a key
/// holds its secret, once.
pub struct Reply {
    pub(crate) answered: Answered,
    pub(crate) body: Value,
}

impl fmt::Debug for Reply {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Reply").field("answered", &self.answered).field("body", &"redacted").finish()
    }
}

impl Reply {
    /// A reply of what was asked for, `body`.
    pub(crate) const fn ok(body: Value) -> Self {
        Self { answered: Answered::Whole, body }
    }
}
