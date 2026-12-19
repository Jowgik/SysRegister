//! Draws a new secret from the operating system's random bits.

use crate::keys::key_store::KeyStore;
use crate::refusal::Refusal;
use zeroize::Zeroizing;

impl KeyStore {
    /// A new key's secret: 32 bytes from the operating system's random bits, wiped when dropped. The one source of every wall
    /// key's secret and every personal value's data key, this service's and the tests'.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when no random bits can be read.
    pub(in crate::keys) fn drawn() -> Result<Zeroizing<[u8; 32]>, Refusal> {
        let mut secret = Zeroizing::new([0_u8; 32]);
        getrandom::fill(secret.as_mut_slice()).map_err(|_no_random| Refusal::WallKeyUnavailable)?;
        Ok(secret)
    }
}
