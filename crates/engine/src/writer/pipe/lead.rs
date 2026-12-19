//! Whether the run in flight goes on.

/// Whether the run in flight goes on or its first batch has ended without committing.
#[derive(Debug)]
pub enum Lead {
    /// No batch is in flight, or the first one flies or committed.
    Going,
    /// The first batch in flight failed or was dropped: the writer ends what is in flight and recovers.
    Failed,
}
