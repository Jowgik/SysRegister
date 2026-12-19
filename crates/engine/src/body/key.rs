//! A public key an act begins, on the wire.

use serde::Deserialize;

/// A public key the act begins for the wall's origin: the agent it belongs to and its 32 bytes; the key's own id is the engine's.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyBody {
    pub(super) agent: String,
    pub(super) public: Vec<u8>,
}
