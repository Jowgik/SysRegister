//! The keeper's place on one wall.

use base::id::{self, Uuid};
use contract::place::{KeyIds, Place};
use trigger::key::KeyNamed;

/// The keeper's place on one wall: the wall and the ids its key is named by there.
#[derive(Debug, Clone)]
pub struct Seat {
    pub(super) wall: Uuid,
    pub(super) ids: KeyIds,
}

impl Seat {
    pub(super) fn place(&self) -> Place {
        Place::new(self.wall, self.ids.clone(), id::issue())
    }

    /// The wall's first agent, which the keeper and the developer's keys sign as.
    pub(super) const fn agent(&self) -> Uuid {
        self.ids.named(&KeyNamed::Agent)
    }
}
