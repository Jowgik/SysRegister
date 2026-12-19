//! What a unit is born with.

use super::under::Under;
use crate::value::Sides;

/// What a unit is born with, set once at its start and never changed: the two sides it may owe and hold by (rule 4) and what it is
/// realized under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Born {
    pub(super) sides: Sides,
    pub(super) under: Under,
}

impl Born {
    /// A unit born with `sides`, realized under `under`.
    #[must_use]
    pub const fn of(sides: Sides, under: Under) -> Self {
        Self { sides, under }
    }
}
