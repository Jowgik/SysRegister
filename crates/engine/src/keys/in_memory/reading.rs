//! Reads a wall's key from the map.

use crate::refusal::Refusal;
use ::store::tag::WallKey;
use base::id::Uuid;
use std::collections::BTreeMap;
use zeroize::Zeroizing;

/// The key kept for a wall.
///
/// # Errors
/// `WallKeyUnavailable` when the lock is poisoned or no key is kept for the wall.
#[cfg(feature = "memory-keys")]
pub(super) fn kept(keys: &std::sync::Mutex<BTreeMap<Uuid, Zeroizing<[u8; 32]>>>, wall: Uuid) -> Result<WallKey, Refusal> {
    let held = keys.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable)?;
    let secret = held.get(&wall).ok_or(Refusal::WallKeyUnavailable)?;
    Ok(WallKey::new(wall, **secret))
}
