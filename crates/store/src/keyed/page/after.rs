//! A page's cursor.

use crate::keyed::page::place::Place;
use base::id::Uuid;

/// A cursor: the place of the last unit of the page before, and the unit. The next page is the units after it in the order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct After {
    pub(super) place: Place,
    pub(super) unit: Uuid,
}

impl After {
    /// The cursor at `unit`, standing at `place`.
    #[must_use]
    pub const fn at(place: Place, unit: Uuid) -> Self {
        Self { place, unit }
    }
}
