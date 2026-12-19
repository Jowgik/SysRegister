//! The sealed commits in the order of their numbers.

use super::blocks::Blocks;
use super::rows::Rows;
use base::id::Uuid;

impl Rows {
    /// The sealed commits' transactions, in the order of their numbers.
    pub(super) fn walked(&self, blocks: &Blocks) -> Vec<(i64, Uuid)> {
        let mut walked: Vec<(i64, Uuid)> = self.headers.iter().filter_map(|header| blocks.sealing(header.id()).map(|commit| (commit, header.id()))).collect();
        walked.sort_unstable();
        walked
    }
}
