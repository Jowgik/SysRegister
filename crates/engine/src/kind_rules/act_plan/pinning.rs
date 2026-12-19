//! Says what a unit or a node is realized under, as the standing reads it.

use record::start::Under;

/// What a unit or a node is realized under, as the standing reads it (`Standing::pin_of`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pinning {
    /// The kind property its start row or its node row holds.
    Under(Under),
    /// A grant node: the wall's gate, pinned to no kind.
    GrantNode,
    /// No unit and no node of the wall has this id.
    UnknownUnit,
}

impl Pinning {
    /// Whether this is a pin to the kind named `kind`.
    #[must_use]
    pub fn names(&self, kind: &str) -> bool {
        match self {
            Self::Under(pin) => pin.name() == kind,
            Self::GrantNode | Self::UnknownUnit => false,
        }
    }
}
