//! Who last asserted a fact before the act.

use base::id::Uuid;

/// The agent of the act that last asserted one fact of one unit before the act being judged: the memory's record of who stated it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Earlier {
    pub(super) unit: Uuid,
    pub(super) attribute: Uuid,
    pub(super) agent: Uuid,
}

impl Earlier {
    /// The fact `attribute` of `unit` was last asserted by an act of `agent`.
    #[must_use]
    pub const fn of(unit: Uuid, attribute: Uuid, agent: Uuid) -> Self {
        Self { unit, attribute, agent }
    }
}
