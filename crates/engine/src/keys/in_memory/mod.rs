//! Is the key service of the tests, its keys held in memory alone.

mod issued;
mod making;
mod opening;
mod reading;
mod refusing;
mod serving;
mod wrapper;

use crate::keys::service::KeyService;
use crate::keys::value_keys::ValueKeys;
use base::id::Uuid;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use zeroize::Zeroizing;

/// The key service of the tests: each wall's key and each personal value's data key drawn from the operating system's random
/// bits and held in memory, behind a lock with no poisoned state passed on. Its maps are private: the service makes a wall's key
/// once (`found`) and draws a value's key once, and nothing else reads or changes them.
#[cfg(feature = "memory-keys")]
#[must_use]
pub fn empty() -> Arc<dyn KeyService> {
    Arc::new(MemoryKeys::new())
}

/// The map behind the lock, and the personal values' data keys it holds.
#[cfg(feature = "memory-keys")]
pub struct MemoryKeys {
    keys: std::sync::Mutex<BTreeMap<Uuid, Zeroizing<[u8; 32]>>>,
    pub(super) values: Arc<std::sync::Mutex<ValueKeys>>,
    /// Armed by `refuse_persist_once`: the next `persist` refuses once, so a test drives the lost-keys path `Writer::staged`
    /// takes when the service cannot write a drawn key.
    refuse_persist: AtomicBool,
}

#[cfg(feature = "memory-keys")]
impl MemoryKeys {
    /// A service holding no wall key and no value key.
    pub(super) fn new() -> Self {
        Self {
            keys: std::sync::Mutex::new(BTreeMap::new()),
            values: Arc::new(std::sync::Mutex::new(ValueKeys::none())),
            refuse_persist: AtomicBool::new(false),
        }
    }
}

#[cfg(feature = "memory-keys")]
impl std::fmt::Debug for MemoryKeys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MemoryKeys").field("keys", &"redacted").finish()
    }
}
