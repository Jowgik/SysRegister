//! Where the next page of a wall's acts starts.

use base::id::Uuid;
use engine::paged::Since;

/// Where the next page of a wall's acts starts: the wall and the sequence the page before it ended on. Made only by this route, from a
/// page it read (`Cursor::after_page`) or from the text it answered (`Cursor::read`); its fields are seen nowhere else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cursor {
    pub(super) wall: Uuid,
    pub(super) sequence: i64,
}

impl Cursor {
    /// The cursor of the page after one that ended on the block `sequence` of `wall`.
    pub(super) const fn after_page(wall: Uuid, sequence: i64) -> Self {
        Self { wall, sequence }
    }

    /// Where the page this cursor asks for starts.
    pub(super) const fn since(&self) -> Since {
        Since::Below(self.sequence)
    }
}
