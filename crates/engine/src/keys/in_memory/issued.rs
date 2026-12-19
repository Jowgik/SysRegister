//! Lists the walls the map holds a key of.

use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};
use zeroize::Zeroizing;

/// Every wall a key is kept for.
///
/// # Errors
/// `WallKeyUnavailable` when the lock is poisoned.
#[cfg(feature = "memory-keys")]
pub(super) fn walls(keys: &std::sync::Mutex<BTreeMap<Uuid, Zeroizing<[u8; 32]>>>) -> Result<BTreeSet<Uuid>, Refusal> {
    let held = keys.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable)?;
    Ok(held.keys().copied().collect())
}
