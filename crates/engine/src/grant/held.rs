//! The grants the gate found an agent to hold.

use crate::grant::decision::Decision;
use action::node::Used;

impl Decision {
    /// The grants the act used, as its act node records them.
    #[must_use]
    pub fn used(&self) -> Used {
        match self {
            Self::Held { grants } => Used::Grants(grants.values().copied().collect()),
            Self::Withheld(_refusal) => Used::Nothing,
        }
    }
}
