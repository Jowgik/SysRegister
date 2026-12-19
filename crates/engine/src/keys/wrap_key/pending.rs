//! Tracks the drawn data keys until the service's database holds them.

use crate::keys::identity::ValueId;
use crate::keys::wrap_key::WrapKey;
use crate::refusal::Refusal;

impl WrapKey {
    /// The data keys drawn since the last persist for this wall, wrapped for the service's database.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service's memory is poisoned; `ValueKeyUnusable` or `ValueSealFailed` as a key fails to wrap.
    pub(in crate::keys) fn pending(&self) -> Result<Vec<(ValueId, Vec<u8>)>, Refusal> {
        let held = self.values.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable)?;
        held.pending.iter().filter(|value| value.wall() == self.wall).map(|value| {
            let data = held.keys.get(value).ok_or(Refusal::ValueErased)?;
            Ok((value.clone(), self.wrapped(value, data)?))
        }).collect()
    }

    /// The keys `values` are no longer pending: the service's database holds them.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service's memory is poisoned.
    pub(in crate::keys) fn persisted(&self, values: &[ValueId]) -> Result<(), Refusal> {
        let mut held = self.values.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable)?;
        for value in values {
            let _gone = held.pending.remove(value);
        }
        Ok(())
    }

    /// This wall's drawn keys are held by the service's memory as its database: nothing is pending.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service's memory is poisoned.
    #[cfg(feature = "memory-keys")]
    pub(in crate::keys) fn clear_pending(&self) -> Result<(), Refusal> {
        let mut held = self.values.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable)?;
        held.pending.retain(|value| value.wall() != self.wall);
        Ok(())
    }
}
