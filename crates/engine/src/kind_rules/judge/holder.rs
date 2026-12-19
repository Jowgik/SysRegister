//! Holds the unit that first stated a claim.

use base::id::Uuid;

/// The unit that first stated a claim, and the comparison its kind declared for that attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holder {
    pub(super) unit: Uuid,
    pub(super) comparison: unit::unique::Comparison,
}
