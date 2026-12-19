//! Where a wall's chain stands.

use super::last::Last;
use crate::verify::Intact;
use base::id::Uuid;

/// Where a wall's chain stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tip {
    pub(super) wall: Uuid,
    pub(super) last: Last,
}

impl Tip {
    /// The tip of a wall with no block yet.
    #[must_use]
    pub const fn new(wall: Uuid) -> Self {
        Self { wall, last: Last::Nothing }
    }

    /// The tip after the last block of a chain the verifier found intact: for a writer resuming. An unchecked block cannot
    /// give a tip; only `Chain::intact` makes an `Intact`.
    #[must_use]
    pub fn after(chain: &Intact) -> Self {
        Self { wall: chain.wall(), last: chain.last() }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// Where the chain ends.
    #[must_use]
    pub fn last(&self) -> Last {
        self.last.clone()
    }
}
