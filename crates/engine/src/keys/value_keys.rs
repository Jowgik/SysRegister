//! Holds the personal values' data keys in the service's memory.

use crate::keys::identity::ValueId;
use std::collections::{BTreeMap, BTreeSet};
use zeroize::Zeroizing;

/// The personal values' data keys this service holds, and those drawn since the last persist: the key service's memory of its own
/// database. A drawn key is wrapped and written by `persist` before the value's row is sent.
pub struct ValueKeys {
    pub(super) keys: BTreeMap<ValueId, Zeroizing<[u8; 32]>>,
    pub(super) pending: BTreeSet<ValueId>,
}

impl std::fmt::Debug for ValueKeys {
    /// The counts alone: the data keys never reach a log.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ValueKeys").field("held", &self.keys.len()).field("pending", &self.pending.len()).finish()
    }
}

impl ValueKeys {
    /// No key held and nothing pending.
    pub(super) fn none() -> Self {
        Self { keys: BTreeMap::new(), pending: BTreeSet::new() }
    }
}
