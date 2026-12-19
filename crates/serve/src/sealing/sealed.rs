//! One wall after a pass.

use super::came::Came;
use base::id::Uuid;

/// One wall and what a pass came to for it.
#[derive(Debug)]
pub struct Sealed {
    pub(super) wall: Uuid,
    pub(super) came: Came,
}

impl Sealed {
    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// What the pass came to.
    #[must_use]
    pub const fn came(&self) -> &Came {
        &self.came
    }
}
