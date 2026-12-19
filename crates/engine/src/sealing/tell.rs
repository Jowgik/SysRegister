//! Tells the seal what a row recomputed to.

use super::recomputed::Recomputed;
use crate::refusal::Refusal;
use seal::table::Table as SealTable;
use seal::verify::Observed;

impl Recomputed {
    /// The row of `table`, which states `stated`, as the seal is told of it: the leaf its fields give, and that it states
    /// another when it does; a refused row gives no leaf, only its refusal's code. No leaf is made for a row: the seal
    /// compares only leaves the rows' fields give.
    pub(super) fn tell(self, table: SealTable, stated: [u8; 32], seen: &mut Observed<Refusal>) {
        match self {
            Self::To(leaf) => {
                seen.leaf(table.clone(), leaf);
                if leaf != stated {
                    seen.differs(table);
                }
            }
            Self::Differs => seen.differs(table),
            Self::Refused(refusal) => seen.refused(table, refusal),
            Self::Unanchored => seen.unverifiable(table),
        }
    }
}
