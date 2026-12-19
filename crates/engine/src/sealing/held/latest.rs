//! The last version row of each held unit.

use super::held_unit::HeldUnit;
use crate::sealing::Rows;
use base::id::Uuid;
use base::mark::Read;
use record::state::VersionRow;
use std::collections::BTreeMap;

impl Rows {
    /// The last version row of each held unit, as stored.
    pub(super) fn latest_of(&self, held: &BTreeMap<Uuid, HeldUnit>) -> Vec<VersionRow<Read>> {
        let mut last: BTreeMap<Uuid, &VersionRow<Read>> = BTreeMap::new();
        for row in self.by_unit.values() {
            if held.contains_key(&row.unit()) && last.get(&row.unit()).is_none_or(|seen| seen.version() < row.version()) {
                let _newer = last.insert(row.unit(), row);
            }
        }
        last.into_values().cloned().collect()
    }
}
