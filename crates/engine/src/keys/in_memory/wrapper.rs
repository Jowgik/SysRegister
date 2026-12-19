//! Gives a wall's wrapping key over the maps.

use crate::keys::in_memory::MemoryKeys;
use crate::keys::wrap_key::WrapKey;
use crate::refusal::Refusal;
use base::id::Uuid;

#[cfg(feature = "memory-keys")]
impl MemoryKeys {
    /// The wrapping key of `wall`: derived from the wall key the map holds, over the map of the values' data keys. The wall's
    /// secret never leaves this method.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the lock is poisoned or no key is kept for the wall.
    pub(super) fn wrapping(&self, wall: Uuid) -> Result<WrapKey, Refusal> {
        let held = self.keys.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable)?;
        let secret = held.get(&wall).ok_or(Refusal::WallKeyUnavailable)?;
        Ok(WrapKey::derived_with(wall, **secret, self.values.clone()))
    }
}
