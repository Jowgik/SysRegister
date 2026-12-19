//! Where the next page of a kind's units starts.

use base::id::Uuid;

/// Where the next page of a kind's units starts: the wall, the kind and the last unit of the page before. Made only by this route, from a
/// page it read (`Cursor::after_page`) or from the text it answered (`Cursor::read`); its fields are seen nowhere else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cursor {
    pub(super) wall: Uuid,
    pub(super) kind: String,
    pub(super) unit: Uuid,
}

impl Cursor {
    /// The cursor of the page after one of `kind` of `wall` that ended on `unit`.
    pub(super) const fn after_page(wall: Uuid, kind: String, unit: Uuid) -> Self {
        Self { wall, kind, unit }
    }
}
