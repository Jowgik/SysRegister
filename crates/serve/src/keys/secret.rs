//! A developer's secret.

use super::kind::KeyKind;
use base::id::Uuid;
use contract::secret;
use std::fmt;
use zeroize::Zeroizing;

/// The bytes of an id in a secret.
pub(super) const ID_BYTES: usize = 16;

/// A developer's secret: the seed of its Ed25519 key, the wall it was made on (the product's project wall), its origin and its key id.
/// As text it is `jk_secret_` then the base64url, without padding, of these 80 bytes in this order: the seed (32), the wall (16), the
/// origin (16) and the key id (16). The agent is not in it: it is drawn when a wall is founded, and `GET /v1/keys/{key}/place` gives it.
pub struct Secret {
    pub(super) kind: KeyKind,
    pub(super) seed: Zeroizing<[u8; secret::BYTES]>,
    pub(super) wall: Uuid,
    pub(super) origin: Uuid,
    pub(super) key: Uuid,
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Secret").field("wall", &self.wall).field("origin", &self.origin).field("key", &self.key).finish_non_exhaustive()
    }
}

impl Secret {
    /// The secret of the key `key` of `origin` made on `wall`, from its seed.
    #[must_use]
    pub const fn of(seed: Zeroizing<[u8; secret::BYTES]>, wall: Uuid, origin: Uuid, key: Uuid) -> Self {
        Self { kind: KeyKind::Secret, seed, wall, origin, key }
    }

    /// The publishable key `key` of `origin` made on `wall`, from its seed.
    #[must_use]
    pub const fn publishable_of(seed: Zeroizing<[u8; secret::BYTES]>, wall: Uuid, origin: Uuid, key: Uuid) -> Self {
        Self { kind: KeyKind::Publishable, seed, wall, origin, key }
    }

    /// Which kind of key this is.
    #[must_use]
    pub fn kind(&self) -> KeyKind {
        self.kind.clone()
    }

    /// The wall the key was made on: the product's project wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The origin the key signs for.
    #[must_use]
    pub const fn origin(&self) -> Uuid {
        self.origin
    }

    /// The key's id.
    #[must_use]
    pub const fn key(&self) -> Uuid {
        self.key
    }
}
