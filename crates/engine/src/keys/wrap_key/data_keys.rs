//! Keeps the data key of a personal value in the service's memory.

use crate::keys::identity::ValueId;
use crate::keys::key_store::KeyStore;
use crate::keys::wrap_key::WrapKey;
use crate::refusal::Refusal;
use zeroize::Zeroizing;

impl WrapKey {
    /// The data key of `value`: the one the service holds, or a new 32-byte draw from the operating system's random bits, kept
    /// and made pending for the service's own database. The one draw is what makes a second seal of the same value the same bytes.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service's memory is poisoned or no random bits can be read.
    pub(super) fn data_key(&self, value: &ValueId) -> Result<Zeroizing<[u8; 32]>, Refusal> {
        let mut held = self.values.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable)?;
        if let Some(key) = held.keys.get(value) {
            return Ok(Zeroizing::new(**key));
        }
        let key = KeyStore::drawn()?;
        let _kept = held.keys.insert(value.clone(), Zeroizing::new(*key));
        let _pending = held.pending.insert(value.clone());
        Ok(key)
    }

    /// The data key the service holds for `value`, if any.
    pub(in crate::keys) fn cached(&self, value: &ValueId) -> Option<Zeroizing<[u8; 32]>> {
        let held = match self.values.lock() {
            Ok(held) => held,
            Err(_poisoned) => return None,
        };
        held.keys.get(value).map(|key| Zeroizing::new(**key))
    }

    /// Keep `data` for `value` in the service's memory, read back from its database: not a new draw, so not pending.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service's memory is poisoned.
    pub(in crate::keys) fn remember(&self, value: &ValueId, data: &[u8; 32]) -> Result<(), Refusal> {
        let mut held = self.values.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable)?;
        let _kept = held.keys.insert(value.clone(), Zeroizing::new(*data));
        Ok(())
    }
}
