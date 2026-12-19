//! Holds a member of a node as the node's rules read it after the act.

use base::fact::Fact;
use base::id::Uuid;

/// A member of a node as the node's rules read it after the act: its id, the kind it is pinned to, the state its kind names, and
/// its facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heard {
    pub(super) id: Uuid,
    pub(super) kind: String,
    pub(super) state: String,
    pub(super) facts: Vec<Fact>,
}

impl Heard {
    /// The member's id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    /// The name of the kind the member is pinned to.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The state the member is in, as its kind's state attribute states it.
    #[must_use]
    pub fn state(&self) -> &str {
        &self.state
    }

    /// The member's facts after the act.
    #[must_use]
    pub fn facts(&self) -> &[Fact] {
        &self.facts
    }
}
