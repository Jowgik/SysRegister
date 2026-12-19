//! The one order a commit seals versions in.

use super::version_row::VersionRow;
use base::id::Uuid;
use std::collections::BTreeSet;

impl<M> VersionRow<M> {
    /// Versions in the one order a commit seals them in and every reader takes them back in: by unit, then by number. The
    /// store returns rows in no defined order (a row removed and put back returns in another place), and a commit's root
    /// depends on the order of its leaves, so no reader takes the store's order.
    pub fn in_sealed_order<R: std::borrow::Borrow<Self>>(rows: &mut [R]) {
        rows.sort_by_key(|held| {
            let row: &Self = held.borrow();
            (row.unit, row.version)
        });
    }

    /// The index of the version of `unit` numbered `version` in the sealed order of `rows` (by unit, then by number), or none
    /// when `rows` holds no such version. The sealed order's own home answers a proof's leaf index by the count of versions
    /// that sort before it, never by a scan of the rows.
    #[must_use]
    pub fn sealed_index<R: std::borrow::Borrow<Self>>(rows: &[R], unit: Uuid, version: i64) -> Option<usize> {
        let order: BTreeSet<(Uuid, i64)> = rows
            .iter()
            .map(|held| {
                let row: &Self = held.borrow();
                (row.unit, row.version)
            })
            .collect();
        if !order.contains(&(unit, version)) {
            return None;
        }
        Some(order.range(..(unit, version)).count())
    }
}
