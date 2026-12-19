//! The reader a proof proved on one wall.

use engine::grant::ReadBy;
use engine::writer::Writer;

/// The reader a proof proved on one wall. Made only by `Front::proven`, and the only way to a read's scope, so no route decides a scope
/// for a reader it did not prove or on a wall the proof does not name.
#[derive(Debug)]
pub struct Reader {
    /// The writer of the wall read.
    pub(super) writer: Writer,
    /// Who reads.
    pub(super) by: ReadBy,
}
