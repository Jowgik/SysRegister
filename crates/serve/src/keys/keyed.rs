//! A project wall founded with its keys.

use base::id::Uuid;
use serde_json::Value;

/// A product's project wall as the front founded it, with the keys it made.
#[derive(Debug)]
pub struct Keyed {
    /// The founding act's transaction.
    pub(crate) founding: Uuid,
    /// Both keys as the reply shows them, once: each with its secret.
    pub(crate) shown: Value,
}
