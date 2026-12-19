//! A wall issued before it is founded.

use crate::writer::Clock;
use base::id::Uuid;

/// A wall the engine issued and has not founded yet: its id, which the founding act's claim names, and the clock its writer will
/// take its times from. Made only by `Walls::foundation`, so no caller names a wall; taken only by `Walls::found`.
#[derive(Debug)]
pub struct Foundation {
    pub(super) wall: Uuid,
    pub(super) clock: Clock,
}

impl Foundation {
    /// The wall the engine issued: what the first agent's founding claim must name.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }
}
