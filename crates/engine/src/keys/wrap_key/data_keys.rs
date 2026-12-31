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

    /// The data key the service holds in memory for `value`, or none.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the service's memory is poisoned: whether it holds the key is not known.
    pub(in crate::keys) fn cached(&self, value: &ValueId) -> Result<Option<Zeroizing<[u8; 32]>>, Refusal> {
        let held = self.values.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable)?;
        Ok(held.keys.get(value).map(|key| Zeroizing::new(**key)))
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

#[cfg(test)]
mod tests {
    use super::{Refusal, ValueId, WrapKey};
    use crate::keys::sealed::Sealed;
    use crate::keys::value_keys::ValueKeys;
    use base::fact::FactValue;
    use base::id::issue;
    use std::sync::{Arc, Mutex};
    use support::failure::Failure;

    /// End the thread by a crash while it holds `values`, which poisons them.
    fn crashes_holding(values: &Mutex<ValueKeys>) {
        let held = values.lock();
        std::panic::resume_unwind(Box::new(held.is_ok()))
    }

    /// A value whose key the service's memory holds, asked for once that memory is poisoned, is refused as a key not available: it was
    /// not erased, and is never told as erased.
    #[test]
    fn correct_a_poisoned_memory_is_never_told_as_an_erased_value() -> Result<(), Failure> {
        let key = WrapKey::derived(issue(), [7_u8; 32]);
        let value = ValueId::fact(key.wall(), issue(), issue(), issue());
        let plain = FactValue::text("a name")?;
        let sealed = Sealed::of(&key, &value, &plain)?;
        let values = Arc::clone(&key.values);
        if std::thread::spawn(move || crashes_holding(&values)).join().is_ok() {
            return Err(Failure::unequal("the end of the thread that holds the values", &"a crash", &"no crash"));
        }
        match key.open(&value, sealed.bytes()) {
            Err(Refusal::WallKeyUnavailable) => Ok(()),
            Err(other) => Err(Failure::unrefused(&Refusal::WallKeyUnavailable, &other)),
            Ok(_plain) => Err(Failure::unrefused(&Refusal::WallKeyUnavailable, &"the value opened from a poisoned memory")),
        }
    }
}
