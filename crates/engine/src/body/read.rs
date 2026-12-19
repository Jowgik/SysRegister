//! A version an act read, on the wire.

use serde::Deserialize;

/// A version of a unit the act read before it asked.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadBody {
    pub(super) unit: String,
    pub(super) version: i64,
}
