//! A key's public half, which Jowgik keeps.

use base::id::Uuid;
use trigger::key::{HeldKey, KeyMeta};

/// A key's public half and its names, which Jowgik keeps: its origin, its id and the public bytes. No secret is in it.
#[derive(Debug, Clone)]
pub struct Half {
    pub(super) origin: Uuid,
    pub(super) key: Uuid,
    pub(super) public: [u8; 32],
    pub(super) agent: Uuid,
    pub(super) meta: Option<KeyMeta>,
}

impl Half {
    /// The key's id.
    pub(crate) const fn key(&self) -> Uuid {
        self.key
    }

    /// The metadata the key's begin act records, none for a key begun before keys carried metadata.
    pub(crate) fn meta(&self) -> Option<KeyMeta> {
        self.meta.clone()
    }

    /// The agent the key signs as: the actor's own agent, one per key begun after keys carried metadata.
    pub(crate) const fn agent(&self) -> Uuid {
        self.agent
    }
}

impl Half {
    /// The public half of the key `held` on a wall's rows: its origin, its id and its bytes, which no secret is part of.
    pub(crate) fn of(held: &HeldKey) -> Self {
        Self { origin: held.origin(), key: held.id(), public: held.bytes(), agent: held.agent(), meta: held.meta().cloned() }
    }
}
