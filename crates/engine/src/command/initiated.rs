//! A trigger started by the wall's own writer.

use base::id::{self, Uuid};
use trigger::source::Caused;

/// A trigger started by the wall's writer, caused by a kind (`Caused`: its name, its version, and a due time or an act): the
/// wall, the trigger's id, the agent the kind names, and the cause. Its fields are private and its makers (`of`, `restored`) are
/// this crate's, so no caller outside the engine builds one, and no outside caller starts an act as a kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Initiated {
    pub(super) wall: Uuid,
    pub(super) id: Uuid,
    pub(super) agent: Uuid,
    pub(super) caused: Caused,
}

impl Initiated {
    /// A trigger the writer starts for the kind that caused it, by the wall's automation agent `agent`: its id is issued now, by the
    /// engine (founder-rulings.md#atoms-and-units).
    pub(crate) fn of(wall: Uuid, agent: Uuid, caused: Caused) -> Self {
        Self::restored(wall, id::issue(), agent, caused)
    }

    /// The wall the trigger belongs to.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The trigger's id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    /// The agent the act is by.
    #[must_use]
    pub const fn agent(&self) -> Uuid {
        self.agent
    }

    /// What caused the trigger.
    #[must_use]
    pub const fn caused(&self) -> &Caused {
        &self.caused
    }
}
