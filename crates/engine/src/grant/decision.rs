//! The gate's decision for one act.

use crate::grant::held::Held;
use action::node::Used;
use node::refusal::Refusal as NodeRefusal;

/// The gate's decision for one act. Its grant is made only by `decide`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// The agent holds the grant for the operation.
    Held(Held),
    /// The agent holds no grant for the operation, or the act calls none, or it founds a wall that is founded: the refusal.
    Withheld(NodeRefusal),
}

impl Decision {
    /// The grant the act used, as its act node records it.
    #[must_use]
    pub const fn used(&self) -> Used {
        match self {
            Self::Held(held) => Used::Grant(held.node),
            Self::Withheld(_refusal) => Used::Nothing,
        }
    }
}
