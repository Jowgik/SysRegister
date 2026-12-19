//! What came of reopening one wall.

use crate::refusal::Refusal;
use crate::writer::Writer;
use base::id::Uuid;

/// A founded wall reopened by `Walls::reopen_all`: the wall, and its writer or the refusal of its open.
#[derive(Debug)]
pub struct Reopened {
    pub(super) wall: Uuid,
    pub(super) writer: Result<Writer, Refusal>,
}

impl Reopened {
    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// Its writer, or the refusal of its open.
    ///
    /// # Errors
    /// The refusal of its open.
    pub const fn writer(&self) -> Result<&Writer, &Refusal> {
        self.writer.as_ref()
    }
}
