//! Is one link of a kind as the file writes it.

use base::fact::Need;
use serde::Deserialize;

/// One link of a kind as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkFile {
    /// The name a start gives the link: the field of the kind.
    pub(super) field: String,
    /// The name of the kind the linked unit must be.
    pub(super) kind: String,
    /// The name of the membership kind whose node joins the started unit and the linked one.
    pub(super) through: String,
    /// The state of the node kind the node a start begins for the link states (founder-rulings.md#place, 2026-12-01, "yes").
    pub(super) state: String,
    /// Whether a start must name a unit for the link.
    required: bool,
}

impl LinkFile {
    /// The need a start is held to.
    pub(super) const fn need(&self) -> Need {
        if self.required { Need::Required } else { Need::Optional }
    }
}
