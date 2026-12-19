//! When one block was committed.

/// When one block of a wall was committed: the block's number and its commit time. The block itself is read from the wall's
/// intact chain (`seal::verify::Intact`), never from here, so the time is the only fact this carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub(super) sequence: i64,
    pub(super) time: i64,
}

impl Commit {
    /// The block numbered `sequence` was committed at `time`.
    #[must_use]
    pub const fn of(sequence: i64, time: i64) -> Self {
        Self { sequence, time }
    }
}
