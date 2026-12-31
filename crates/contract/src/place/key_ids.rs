//! Is the ids a key is named by.

use base::id::Uuid;
use trigger::key::KeyNamed;

/// The three ids a key is named by: its origin, its own id and its agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyIds {
    origin: Uuid,
    id: Uuid,
    pub(super) agent: Uuid,
}

impl KeyIds {
    /// The ids of the key `id` of `origin`, belonging to `agent`.
    #[must_use]
    pub const fn new(origin: Uuid, id: Uuid, agent: Uuid) -> Self {
        Self { origin, id, agent }
    }

    /// The id a key asks by `name`, as `OriginKey::new` and `PublicKey::parse` take it.
    #[must_use]
    pub const fn named(&self, name: &KeyNamed) -> Uuid {
        match name {
            KeyNamed::Origin => self.origin,
            KeyNamed::Id => self.id,
            KeyNamed::Agent => self.agent,
        }
    }

    /// The same origin and agent under the key `id`: another key of theirs.
    #[must_use]
    pub const fn with_id(self, id: Uuid) -> Self {
        Self { id, ..self }
    }
}
