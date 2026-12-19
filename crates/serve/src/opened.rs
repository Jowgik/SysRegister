//! What the front holds of an open wall.

use contract::wire::Environment;
use engine::writer::Writer;

/// A wall this front holds open: its environment and its one writer.
#[derive(Debug, Clone)]
pub struct Opened {
    pub(crate) environment: Environment,
    pub(crate) writer: Writer,
}
