//! What a page of a query continues after.

use super::scalar::Scalar;
use serde::{Deserialize, Serialize};

/// What a page continues after: the query it was made for, and the last unit's place in the order.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cursor {
    pub(super) query: String,
    pub(super) value: Option<Scalar>,
    pub(super) unit: String,
}
