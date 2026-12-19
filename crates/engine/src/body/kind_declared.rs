//! A kind version an act declares, on the wire.

use serde::Deserialize;

/// A kind version the act declares, as the engine stores it: the class number, the name, the version and the class's body bytes.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindDeclaredBody {
    pub(super) class: i64,
    pub(super) name: String,
    pub(super) version: i64,
    pub(super) body: Vec<u8>,
}
