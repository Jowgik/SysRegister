//! A caller whose proof held.

use base::id::Uuid;
use contract::wire::Environment;

/// A caller whose proof held: the key it proved with, the agent it proved for, the wall it proved on, and that wall's environment,
/// which sets its limit.
#[derive(Debug, Clone)]
pub struct Caller {
    pub(super) key: Uuid,
    pub(super) agent: Uuid,
    pub(super) wall: Uuid,
    pub(super) environment: Environment,
}

impl Caller {
    /// The key the proof held under.
    #[must_use]
    pub const fn key(&self) -> Uuid {
        self.key
    }

    /// The agent the proof's claim names, which the key proved.
    #[must_use]
    pub const fn agent(&self) -> Uuid {
        self.agent
    }

    /// The wall the proof held on.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }
}
