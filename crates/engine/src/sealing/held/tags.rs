//! Whether any row of a wall fails its tag.

/// Whether the scan of the tags found any row failing: the writer then reads around such rows and decides from the rest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tags {
    /// Every row read holds its tag.
    Hold,
    /// At least one row fails its tag.
    Fail,
}
