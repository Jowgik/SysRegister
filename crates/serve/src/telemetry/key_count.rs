//! One key's counts on one wall.

/// One key's proofs on one wall, under the agent it proved for.
#[derive(Debug)]
pub struct KeyCount {
    pub(super) proven: usize,
    pub(super) within: usize,
    pub(super) over: usize,
    pub(super) peak: u32,
    pub(super) limit: u32,
}
