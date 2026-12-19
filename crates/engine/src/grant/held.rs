//! The grant the gate found an agent to hold.

use action::operation::Operation;
use base::id::Uuid;

/// The grant the gate found an agent to hold for an act's operation: the grant node and the operation it grants. Made only by
/// `decide`, so no act can claim a grant the gate did not find.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub(super) node: Uuid,
    pub(super) operation: Operation,
}

impl Held {
    /// The grant node the agent holds the grant at.
    #[must_use]
    pub const fn node(&self) -> Uuid {
        self.node
    }

    /// The operation the grant is for.
    #[must_use]
    pub fn operation(&self) -> Operation {
        self.operation.clone()
    }
}
