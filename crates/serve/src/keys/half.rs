//! A key's public half, which Jowgik keeps.

use base::id::Uuid;
use trigger::key::HeldKey;

/// A key's public half and its names, which Jowgik keeps: its origin, its id and the public bytes. No secret is in it.
#[derive(Debug, Clone)]
pub struct Half {
    pub(super) origin: Uuid,
    pub(super) key: Uuid,
    pub(super) public: [u8; 32],
}

impl Half {
    /// The key's id.
    pub(crate) const fn key(&self) -> Uuid {
        self.key
    }
}

impl Half {
    /// The public half of the key `held` on a wall's rows: its origin, its id and its bytes, which no secret is part of.
    pub(crate) fn of(held: &HeldKey) -> Self {
        Self { origin: held.origin(), key: held.id(), public: held.bytes() }
    }
}
