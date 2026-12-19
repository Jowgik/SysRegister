//! What is held out.

use super::why::Why;
use base::id::Uuid;

/// What is held out: a unit, a node or an origin key, by its id, the act (transaction) whose failing row touches it, and why.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct HeldUnit {
    pub(super) unit: Uuid,
    pub(super) act: Uuid,
    pub(super) why: Why,
}

impl HeldUnit {
    /// The unit, node or origin key that is refused.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// The act whose row fails.
    #[must_use]
    pub const fn act(&self) -> Uuid {
        self.act
    }

    /// Why it is held out.
    #[must_use]
    pub const fn why(&self) -> &Why {
        &self.why
    }
}
