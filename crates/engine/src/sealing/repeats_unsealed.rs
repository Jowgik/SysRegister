//! The repeats no block of the wall accounts for.

use super::blocks::Blocks;
use super::lost::Carried;
use super::reached::Reached;
use super::rows::Rows;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use seal::table::Table as SealTable;
use seal::verify::Finding;
use std::collections::{BTreeSet, HashSet};
use transaction::Header;

impl Rows {
    /// The repeats no block seals, read or unreadable, each named by its trigger; and a repeat whose first refusal's transaction
    /// is no transaction of the wall, named orphaned by that transaction.
    pub(super) fn repeats_unsealed(&self, blocks: &Blocks) -> BTreeSet<Finding<Refusal>> {
        let txs: HashSet<Uuid> = self.headers.iter().map(Header::<crate::cause::Cause, Read>::id).collect();
        let mut found = BTreeSet::new();
        for (trigger, rows) in self.repeats.iter() {
            if !blocks.repeats.contains_key(trigger) {
                let _new = found.insert(Finding::<Refusal>::RepeatNotSealed { trigger: *trigger });
            }
            for row in rows.iter().filter(|row| !txs.contains(&row.first())) {
                let _new = found.insert(Finding::<Refusal>::RowOrphaned { table: SealTable::Repeats, key: row.first() });
            }
        }
        for gone in self.lost.iter().filter(|gone| gone.reached == Reached::Repeat) {
            if let Carried::Key(trigger) = gone.key
                && !blocks.repeats.contains_key(&trigger)
            {
                let _new = found.insert(Finding::<Refusal>::RepeatNotSealed { trigger });
            }
        }
        found
    }
}
