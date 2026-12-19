//! What one unit holds in one measure.

use base::id::Uuid;

/// What one unit holds in one measure, as the act leaves it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Balance {
    pub(super) unit: Uuid,
    pub(super) measure: Uuid,
    pub(super) minor: i64,
}

impl Balance {
    /// `unit` holds `minor` in `measure`.
    #[must_use]
    pub const fn of(unit: Uuid, measure: Uuid, minor: i64) -> Self {
        Self { unit, measure, minor }
    }
}
