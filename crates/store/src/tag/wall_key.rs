//! The key a wall's rows are tagged under.

use crate::tag::tag_refusal::TagRefusal;
use base::id::Uuid;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::fmt;
use zeroize::{Zeroize, Zeroizing};

/// Names this encoding, so a tag of another purpose or version can never be read as a row's.
const NAME: &str = "jowgik.row.tag.1";

/// A wall's key for its rows' tags: the wall and a 32-byte secret. The secret is read by no getter and printed by no `Debug`;
/// it is used only by `tag` and `holds`. The key has one owner: it is not `Clone`, and its secret is wiped when that owner
/// leaves scope (`Zeroizing`).
pub struct WallKey {
    wall: Uuid,
    secret: Zeroizing<[u8; 32]>,
}

impl WallKey {
    /// The key of `wall` holding `secret`: made by the key service, which holds the secrets outside the database. The bytes
    /// given are the key's from here, wiped when it is dropped, and this call's copy of them is wiped before it returns; the
    /// key service's own copy is the service's.
    #[must_use]
    pub fn new(wall: Uuid, mut secret: [u8; 32]) -> Self {
        let key = Self { wall, secret: Zeroizing::new(secret) };
        secret.zeroize();
        key
    }

    /// The wall the key belongs to.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    fn start(&self, row: &[u8; 32]) -> Result<Hmac<Sha256>, TagRefusal> {
        let mut mac = Hmac::<Sha256>::new_from_slice(self.secret.as_slice()).map_err(|_unusable| TagRefusal::KeyUnusable)?;
        mac.update(NAME.as_bytes());
        mac.update(self.wall.as_bytes());
        mac.update(row);
        Ok(mac)
    }

    /// The tag of a row's leaf under this wall's key.
    ///
    /// # Errors
    /// `KeyUnusable` when the key cannot start a tag.
    pub fn tag(&self, row: &[u8; 32]) -> Result<[u8; 32], TagRefusal> {
        Ok(self.start(row)?.finalize().into_bytes().into())
    }

    /// Whether `tag` is the tag of the row's leaf under this wall's key, compared in constant time.
    ///
    /// # Errors
    /// `Mismatch` when it is not; `KeyUnusable` when the key cannot start a tag.
    pub fn holds(&self, row: &[u8; 32], tag: &[u8]) -> Result<(), TagRefusal> {
        self.start(row)?.verify_slice(tag).map_err(|_differs| TagRefusal::Mismatch)
    }
}

impl fmt::Debug for WallKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WallKey").field("wall", &self.wall).field("secret", &"redacted").finish()
    }
}
