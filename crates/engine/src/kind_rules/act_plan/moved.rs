//! Holds one state step of a unit.

use base::id::Uuid;

/// One state step of a unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    pub(super) unit: Uuid,
    pub(super) from: String,
    pub(super) to: String,
}

impl Moved {
    /// The unit that moves.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// The state it leaves.
    #[must_use]
    pub fn from(&self) -> &str {
        &self.from
    }

    /// The state it reaches.
    #[must_use]
    pub fn to(&self) -> &str {
        &self.to
    }
}
