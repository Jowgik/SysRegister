//! Makes a new wall's key in the map.

use crate::keys::key_store::KeyStore;
use crate::refusal::Refusal;
use ::store::tag::WallKey;
use base::id::Uuid;
use std::collections::BTreeMap;
use zeroize::Zeroizing;

/// A new wall's key, made and kept.
///
/// # Errors
/// `WallKeyUnavailable` when no random bits can be read, the lock is poisoned or the wall holds a key already.
#[cfg(feature = "memory-keys")]
pub(super) fn made(keys: &std::sync::Mutex<BTreeMap<Uuid, Zeroizing<[u8; 32]>>>, wall: Uuid) -> Result<WallKey, Refusal> {
    let secret = KeyStore::drawn()?;
    let key = WallKey::new(wall, *secret);
    let mut held = keys.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable)?;
    if held.insert(wall, secret).is_some() {
        return Err(Refusal::WallKeyUnavailable);
    }
    Ok(key)
}
