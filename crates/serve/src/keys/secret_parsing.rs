//! The reading of a secret from its text.

use super::kind::{SECRET_PREFIX, SECRET_PREFIX_BEFORE};
use super::secret::{ID_BYTES, Secret};
use base::id::{self, Uuid};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use contract::refusal::Refusal;
use contract::secret;
use zeroize::Zeroizing;

/// An id read from sixteen bytes of a secret.
fn id_of(bytes: &[u8]) -> Result<Uuid, Refusal> {
    let held = <[u8; ID_BYTES]>::try_from(bytes).map_err(|_wrong_length| Refusal::SecretUnread)?;
    id::from_bytes(held).map_err(|_not_an_id| Refusal::SecretUnread)
}

impl Secret {
    /// The secret of its text: `sreg_secret_` or the old `jk_secret_`, and the base64url of exactly 80 bytes whose last three groups of
    /// 16 are ids.
    ///
    /// # Errors
    /// `SecretUnread` when the text is not one of the two prefixes and the base64url of exactly 80 bytes whose last three groups of 16 are
    /// ids.
    pub fn parse(text: &str) -> Result<Self, Refusal> {
        let encoded = if text.starts_with(SECRET_PREFIX) {
            text.strip_prefix(SECRET_PREFIX).ok_or(Refusal::SecretUnread)?
        } else {
            text.strip_prefix(SECRET_PREFIX_BEFORE).ok_or(Refusal::SecretUnread)?
        };
        let bytes = Zeroizing::new(URL_SAFE_NO_PAD.decode(encoded).map_err(|_not_base64url| Refusal::SecretUnread)?);
        let (seed, rest) = bytes.split_at_checked(secret::BYTES).ok_or(Refusal::SecretUnread)?;
        let (wall, rest) = rest.split_at_checked(ID_BYTES).ok_or(Refusal::SecretUnread)?;
        let (origin, key) = rest.split_at_checked(ID_BYTES).ok_or(Refusal::SecretUnread)?;
        let seed = Zeroizing::new(<[u8; secret::BYTES]>::try_from(seed).map_err(|_wrong_length| Refusal::SecretUnread)?);
        Ok(Self { seed, wall: id_of(wall)?, origin: id_of(origin)?, key: id_of(key)? })
    }
}
