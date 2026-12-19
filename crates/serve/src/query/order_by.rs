//! The order of a query on the wire.

use serde::{Deserialize, Serialize};

/// The order on the wire: one fact by name, ascending unless `desc`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrderBy {
    pub(super) fact: String,
    pub(super) desc: Option<bool>,
}
