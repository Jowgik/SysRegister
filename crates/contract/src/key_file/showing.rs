//! Shows a key as the wire names it.

use crate::key_file::held_key::KeyFile;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;

impl KeyFile {
    /// The key's public half and its ids, as the wire names a wall's key; `agent` is the agent of the wall it is shown for.
    #[must_use]
    pub fn shown(&self, agent: Value) -> Value {
        [
            ("origin", Value::String(self.origin.to_string())),
            ("id", Value::String(self.id.to_string())),
            ("agent", agent),
            ("public", Value::String(STANDARD.encode(&self.public))),
        ]
        .into_iter()
        .collect()
    }
}
