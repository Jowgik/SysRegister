//! What a unit holds in each measure now.

use super::unit_bodies::HoldingAnswer;
use crate::Front;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use record::state::VersionRow;
use record::value::HoldingRow;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

impl Front {
    /// What the unit holds in each measure now, in the order of the measures' ids: of the holding rows of each measure, the one the unit's
    /// latest version made (its last line when one transaction made several), `versions` being the unit's version rows, each made by one
    /// transaction. The balance is the row's own, never summed here.
    ///
    /// # Errors
    /// `TransactionUnknown` for a holding whose transaction made no version of the unit.
    pub(super) fn holdings_of(rows: &[HoldingRow<Marked>], versions: &[VersionRow<Marked>]) -> Result<Vec<HoldingAnswer>, Refusal> {
        let made: BTreeMap<Uuid, i64> = versions.iter().map(|version| (version.tx(), version.version())).collect();
        let mut latest: BTreeMap<Uuid, (i64, i64, &HoldingRow<Marked>)> = BTreeMap::new();
        for row in rows {
            let version = *made.get(&row.tx()).ok_or(Refusal::TransactionUnknown)?;
            match latest.entry(row.measure()) {
                Entry::Vacant(vacant) => {
                    let _first = vacant.insert((version, row.line(), row));
                }
                Entry::Occupied(mut held) => {
                    if (version, row.line()) > (held.get().0, held.get().1) {
                        let _earlier = held.insert((version, row.line(), row));
                    }
                }
            }
        }
        Ok(latest.into_iter().map(|(measure, (_version, _line, row))| HoldingAnswer { measure: measure.to_string(), balance: row.balance(), transaction: row.tx().to_string() }).collect())
    }
}
