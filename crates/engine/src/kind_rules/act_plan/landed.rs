//! Holds one leg of an act's value.

use base::id::Uuid;

/// One leg of an act's value: the unit it lands on, its measure and its signed amount.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Landed {
    pub(super) unit: Uuid,
    pub(super) measure: Uuid,
    pub(super) minor: i64,
}

impl Landed {
    /// The unit the leg lands on.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// The measure.
    #[must_use]
    pub const fn measure(&self) -> Uuid {
        self.measure
    }

    /// The signed amount: a path lowers the unit it leaves and raises the unit it reaches.
    #[must_use]
    pub const fn minor(&self) -> i64 {
        self.minor
    }
}
