//! Is the access of a kind as the file writes it.

use serde::Deserialize;
use unit::access::Access;

/// Whether a primitive act may change a kind's units, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessWord {
    /// A primitive act may change the units.
    Open,
    /// Only an operation may.
    Closed,
}

impl AccessWord {
    /// The engine's access.
    pub(super) const fn access(&self) -> Access {
        match self {
            Self::Open => Access::Open,
            Self::Closed => Access::Closed,
        }
    }
}
