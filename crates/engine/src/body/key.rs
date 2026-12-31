//! A public key an act begins, on the wire.

use serde::Deserialize;

/// A public key the act begins for the wall's origin: the agent it belongs to and its 32 bytes; the key's own id is the engine's.
/// A key made after keys carried metadata also names its name, reason, tag and role; a body that names none of the four is read
/// as an earlier contract's key (`Keying::Begin`), so old recovered commands replay as they were written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyBody {
    pub(super) agent: String,
    pub(super) public: Vec<u8>,
    pub(super) name: Option<String>,
    pub(super) reason: Option<String>,
    pub(super) tag: Option<String>,
    pub(super) role: Option<String>,
}
