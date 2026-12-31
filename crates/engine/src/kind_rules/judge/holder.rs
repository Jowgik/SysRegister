//! Holds the unit that first stated a claim.

use base::id::Uuid;
use unit::unique::UniqueKey;

/// The unit that first stated a claim, and the key it claimed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holder {
    pub(super) unit: Uuid,
    pub(super) key: UniqueKey,
}
