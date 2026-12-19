//! The grouping of rows by their unit.

use base::id::Uuid;
use contract::refusal::Refusal;
use std::collections::{BTreeMap, BTreeSet};

/// The rows of `rows` grouped by the unit `unit_of` names, each of `units` with its group, empty when it has no row.
///
/// # Errors
/// `UnitUnknown` for a row of a unit outside `units`.
pub(super) fn by_unit<T>(units: &BTreeSet<Uuid>, rows: Vec<T>, unit_of: fn(&T) -> Uuid) -> Result<BTreeMap<Uuid, Vec<T>>, Refusal> {
    let mut grouped: BTreeMap<Uuid, Vec<T>> = units.iter().map(|unit| (*unit, Vec::new())).collect();
    for row in rows {
        grouped.get_mut(&unit_of(&row)).ok_or(Refusal::UnitUnknown)?.push(row);
    }
    Ok(grouped)
}
