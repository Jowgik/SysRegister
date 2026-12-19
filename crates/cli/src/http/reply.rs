//! One reply of the front.

use serde_json::Value;

/// One reply: its status and its JSON.
#[derive(Debug)]
pub struct Reply {
    pub(super) status: u16,
    pub(super) body: Value,
}

impl Reply {
    /// The HTTP status.
    #[must_use]
    pub const fn status(&self) -> u16 {
        self.status
    }

    /// The JSON body.
    #[must_use]
    pub const fn body(&self) -> &Value {
        &self.body
    }

    /// The JSON body, taken.
    #[must_use]
    pub fn into_body(self) -> Value {
        self.body
    }
}
