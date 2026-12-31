//! One key's counts on one wall.

use super::count::Count;

/// One key's proofs on one wall, under the agent it proved for.
#[derive(Debug, Clone)]
pub struct KeyCount {
    pub(super) proven: Count,
    pub(super) within: Count,
    pub(super) over: Count,
    pub(super) peak: u32,
    /// Requests a second the key's environment allows; none when it states no limit.
    pub(super) limit: Option<u32>,
}
