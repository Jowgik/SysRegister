//! A kind named on the wire.

use serde::Deserialize;

/// A kind named by its name and version.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindBody {
    pub(super) name: String,
    pub(super) version: i64,
}

/// The kind a trigger or a transaction is realized under: the generic kind of its atom, or a kind named.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnderBody {
    Generic,
    Kind(KindBody),
}
