//! A node the link of a start expands to.

use base::id::Uuid;

/// A node a start's link expands to (founder-rulings.md#place, 2026-12-01: "yes" to "may the link lane build points 1 to 6 as
/// proposed above"): the node the wall writer begins from the link its kind declares, holding the started unit and the linked one.
/// It is part of the start's own operation, never a join or a begun node the caller asked for, so it is the one record of which
/// begun nodes the start made (`Content::used`) and of the kind the linked unit must be (`plan`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expanded {
    pub(super) node: Uuid,
    pub(super) target: Uuid,
    pub(super) kind: String,
}

impl Expanded {
    /// The unit the link names.
    pub(crate) const fn target(&self) -> Uuid {
        self.target
    }

    /// The name of the kind the link declares the linked unit to be.
    pub(crate) fn kind(&self) -> &str {
        &self.kind
    }
}
