//! The reading of a secret from its text.

use super::kind::KeyKind;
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
        Self::parse_as(text, KeyKind::Secret)
    }

    /// The key of `kind` its text holds: its prefix and the same 80 bytes. A secret is never read from a publishable key's text, nor the
    /// other way, so a browser's key cannot sign as the developer.
    ///
    /// # Errors
    /// `SecretUnread` when the text is not `kind`'s prefix (or the prefix it was made under before 2026-12-14) and the base64url of
    /// exactly 80 bytes whose last three groups of 16 are ids.
    pub fn parse_as(text: &str, kind: KeyKind) -> Result<Self, Refusal> {
        let encoded = if text.starts_with(kind.prefix()) {
            text.strip_prefix(kind.prefix()).ok_or(Refusal::SecretUnread)?
        } else {
            text.strip_prefix(kind.prefix_before()).ok_or(Refusal::SecretUnread)?
        };
        let bytes = Zeroizing::new(URL_SAFE_NO_PAD.decode(encoded).map_err(|_not_base64url| Refusal::SecretUnread)?);
        let (seed, rest) = bytes.split_at_checked(secret::BYTES).ok_or(Refusal::SecretUnread)?;
        let (wall, rest) = rest.split_at_checked(ID_BYTES).ok_or(Refusal::SecretUnread)?;
        let (origin, key) = rest.split_at_checked(ID_BYTES).ok_or(Refusal::SecretUnread)?;
        let seed = Zeroizing::new(<[u8; secret::BYTES]>::try_from(seed).map_err(|_wrong_length| Refusal::SecretUnread)?);
        Ok(Self { kind, seed, wall: id_of(wall)?, origin: id_of(origin)?, key: id_of(key)? })
    }
}
