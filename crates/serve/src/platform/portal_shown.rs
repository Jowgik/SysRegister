//! The answer that tells a portal which ids its claims name.

use super::wall::Platform;
use serde_json::{Value, json};
use trigger::key::KeyNamed;

impl Platform {
    /// The ids a portal names in its claims on the platform wall: the operator's origin and agent, under the portal's key.
    pub(crate) fn shown(&self) -> Value {
        let key = self.place.key();
        json!({
            "wall": self.place.wall().to_string(),
            "origin": key.named(&KeyNamed::Origin).to_string(),
            "agent": key.named(&KeyNamed::Agent).to_string(),
            "action": self.place.action().to_string(),
            "key": self.portal.to_string(),
        })
    }
}
