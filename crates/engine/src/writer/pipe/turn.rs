//! Whether a batch may go on.

/// Whether a batch may go on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Turn {
    /// Every batch it waited for has committed.
    Mine,
    /// A batch before it failed: it is rolled back.
    Dropped,
}
