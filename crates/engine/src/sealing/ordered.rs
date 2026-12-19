//! Every transaction of a wall in the order it was applied.

use super::blocks::Blocks;
use super::rows::Rows;
use base::id::Uuid;

impl Rows {
    /// Every transaction of the wall in the order it was applied: by its time, the sealed ones by their commit number, a
    /// transaction no block names after the sealed ones of its time.
    pub(super) fn ordered(&self, blocks: &Blocks) -> Vec<Uuid> {
        let mut all: Vec<(i64, Option<i64>, Uuid)> =
            self.headers.iter().map(|header| (header.time(), blocks.sealing(header.id()), header.id())).collect();
        all.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| match (left.1, right.1) {
            (Some(a), Some(b)) => a.cmp(&b),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => left.2.cmp(&right.2),
        }));
        all.into_iter().map(|(_time, _commit, tx)| tx).collect()
    }
}
