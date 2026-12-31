//! The reader a proof proved on one wall.

use base::id::Uuid;
use engine::writer::Writer;

/// The reader a proof proved on one wall. Made only by `Front::proven`, and the only way to a read's scope, so no route decides a scope
/// for a reader it did not prove or on a wall the proof does not name.
#[derive(Debug)]
pub struct Reader {
    /// The writer of the wall read.
    pub(super) writer: Writer,
    /// The agent of the wall that reads: the one a key of the wall proved, the wall's platform administration agent for a superuser's
    /// read through the portal (ADR 0017).
    pub(super) agent: Uuid,
}
