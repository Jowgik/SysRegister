//! Is the line of a service file that did not read.

use serde_json::error::Category;

/// The line of a service file that did not read as its route's line: its number, from 1, and the JSON error's category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineFault {
    pub(super) line: usize,
    pub(super) category: Category,
}

impl LineFault {
    /// The fault of line `line`, from 1, read with the JSON error `category`.
    #[must_use]
    pub const fn new(line: usize, category: Category) -> Self {
        Self { line, category }
    }
}
