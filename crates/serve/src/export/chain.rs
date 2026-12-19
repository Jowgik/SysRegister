//! One unit's chain of versions.

use super::stood::Stood;
use base::id::Uuid;

/// One unit's chain: every version it had through the dump's act, in order.
#[derive(Debug)]
pub struct Chain {
    pub(super) unit: Uuid,
    pub(super) versions: Vec<Stood>,
}
