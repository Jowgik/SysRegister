//! Is where a key signs.

use crate::place::key_ids::KeyIds;
use base::id::Uuid;
use trigger::claim::Named;

/// Where a key signs: the wall, the key's ids and the action its claims name there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    wall: Uuid,
    key: KeyIds,
    action: Uuid,
}

impl Place {
    /// The key `key` signing on `wall` under `action`.
    #[must_use]
    pub const fn new(wall: Uuid, key: KeyIds, action: Uuid) -> Self {
        Self { wall, key, action }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The key's ids.
    #[must_use]
    pub fn key(&self) -> KeyIds {
        self.key.clone()
    }

    /// The action its claims name.
    #[must_use]
    pub const fn action(&self) -> Uuid {
        self.action
    }

    /// The same wall and action under another key of the same origin and agent.
    #[must_use]
    pub const fn with_key(self, id: Uuid) -> Self {
        Self { key: self.key.with_id(id), ..self }
    }

    /// The id the claim `claim` asks by `name`, as `Claim::new`, `Received::restored` and `Signer::new` take it.
    #[must_use]
    pub const fn named(&self, claim: Uuid, name: &Named) -> Uuid {
        match name {
            Named::Wall => self.wall,
            Named::Id => claim,
            Named::Agent => self.key.agent,
            Named::Action => self.action,
        }
    }
}
