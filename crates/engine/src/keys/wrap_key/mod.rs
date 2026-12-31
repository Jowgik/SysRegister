//! Is the wall's wrapping key, under which every personal value of the wall is sealed.

mod cipher;
mod data_keys;
mod deriving;
mod hmac_key;
mod nonces;
mod opening;
mod pending;
mod sealing;
mod wrapping;

use crate::keys::value_keys::ValueKeys;
use base::id::Uuid;
use std::fmt;
use std::sync::Arc;
use zeroize::Zeroizing;

/// The wall's wrapping key for personal values (design.md section 8, "key service: wall keys, sensitive-value keys";
/// founder-rulings.md#erasure: "erasure deletes the value's key in a key store outside the record's database"). One per isolation
/// unit (a wall today), derived from the wall key the service already holds by a domain separation. A data key is drawn from the
/// operating system's random bits once for each personal value and kept, wrapped under this key, in the key service's own
/// database; the value's row holds only its ciphertext and tag. The wrapping key never leaves the key service.
pub struct WrapKey {
    wall: Uuid,
    secret: Zeroizing<[u8; 32]>,
    values: Arc<std::sync::Mutex<ValueKeys>>,
}

impl fmt::Debug for WrapKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WrapKey").field("wall", &self.wall).field("secret", &"redacted").finish_non_exhaustive()
    }
}

impl WrapKey {
    /// The wall the key belongs to.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }
}
