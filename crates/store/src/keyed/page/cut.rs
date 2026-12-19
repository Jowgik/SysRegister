//! A held step's cursor.

use crate::keyed::page::scalar::Scalar;
use base::id::Uuid;

/// A held step's cursor: the value and the unit the page before ended at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cut {
    pub(super) value: Scalar,
    pub(super) unit: Uuid,
}
