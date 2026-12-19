//! Dates each version of a unit's chain.

use super::dated_version::InForce;
use crate::refusal::Refusal;
use base::id::Uuid;
use record::effect::Held as FactHeld;
use record::refusal::Refusal as RecordRefusal;
use std::collections::{BTreeMap, BTreeSet};

/// Each version of one unit's chain with the business date in force on it, in version order: the facts of the marked attribute
/// `marked`, each held to a version of the chain by wall, unit and transaction, are applied version by version and line by line by
/// the record unit's one rule of what a statement leaves (`record::effect::Held::after_all`). A version on which the marked fact is
/// not in force (never stated, or taken back) has no business date and is not listed: the read never invents one. The date is
/// decoded in Rust through the value's own type (design/as-of.md 29), never in SQL.
///
/// # Errors
/// `VersionOfAnotherUnit` when the versions are not of one unit of one wall; `RowForeign` when a fact is of another wall or unit
/// than the versions, or of a transaction no version names; `BusinessDateNotTime` when the marked fact in force holds a value that
/// is no time.
pub fn dates_in_force<'a>(
    marked: Uuid,
    versions: &'a [record::state::VersionRow<base::mark::Read>],
    facts: &[record::fact::FactRow<base::mark::Read>],
) -> Result<Vec<InForce<'a>>, Refusal> {
    let mut ordered: Vec<&'a record::state::VersionRow<base::mark::Read>> = versions.iter().collect();
    ordered.sort_by_key(|row| row.version());
    let Some(first) = ordered.first().copied() else { return Ok(Vec::new()) };
    if ordered.iter().any(|row| row.wall() != first.wall() || row.unit() != first.unit()) {
        return Err(Refusal::Record(RecordRefusal::VersionOfAnotherUnit));
    }
    let carried: BTreeSet<Uuid> = ordered.iter().map(|row| row.tx()).collect();
    let mut by_tx: BTreeMap<Uuid, Vec<&record::fact::FactRow<base::mark::Read>>> = BTreeMap::new();
    for fact in facts {
        if fact.wall() != first.wall() || fact.unit() != first.unit() || !carried.contains(&fact.tx()) {
            return Err(Refusal::Record(RecordRefusal::RowForeign));
        }
        if fact.attribute() != marked {
            continue;
        }
        match by_tx.entry(fact.tx()) {
            std::collections::btree_map::Entry::Vacant(own) => {
                let _first = own.insert(vec![fact]);
            }
            std::collections::btree_map::Entry::Occupied(mut own) => own.get_mut().push(fact),
        }
    }
    for own in by_tx.values_mut() {
        own.sort_by_key(|fact| fact.line());
    }
    let mut held = FactHeld::Never;
    let mut dated = Vec::with_capacity(ordered.len());
    for version in ordered {
        if let Some(own) = by_tx.get(&version.tx()) {
            held = held.after_all(own.iter().map(|fact| (fact.stance(), fact.value())));
        }
        match &held {
            FactHeld::Asserted(value) => dated.push(InForce { version, date: value.time_or(Refusal::BusinessDateNotTime)? }),
            FactHeld::Never | FactHeld::Retracted => {}
        }
    }
    Ok(dated)
}
