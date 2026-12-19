//! One link a kind declares.

use crate::links::begins::Begins;
use base::fact::Need;

/// One link a kind declares: the kind of the unit a start names for it, the kind of node that joins the started unit and that one,
/// and whether a start must name one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub(super) target: String,
    pub(super) through: String,
    /// The state the begun node states (founder-rulings.md#place, 2026-12-01, "yes": the link declaration names it).
    pub(super) begins: Begins,
    pub(super) need: Need,
}

impl Link {
    /// The name of the kind the linked unit must be.
    #[must_use]
    pub fn target(&self) -> &str {
        &self.target
    }

    /// The name of the kind of node that joins the started unit and the linked one.
    #[must_use]
    pub fn through(&self) -> &str {
        &self.through
    }

    /// The state the node a start begins for the link states.
    #[must_use]
    pub const fn begins(&self) -> &Begins {
        &self.begins
    }

    /// Whether a start of the kind must name a unit for the link.
    #[must_use]
    pub fn need(&self) -> Need {
        self.need.clone()
    }
}
