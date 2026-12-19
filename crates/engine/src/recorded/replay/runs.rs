//! Parts the acts of a record into the batches they were sealed in.

use crate::recorded::{Act, Record};

impl Record {
    /// The acts in runs, each run the acts of one batch: consecutive acts whose blocks hold the same root.
    pub(super) fn runs(acts: &[Act]) -> impl Iterator<Item = &[Act]> {
        acts.chunk_by(|earlier, later| earlier.root == later.root)
    }
}
