//! The folding of a unit's rows into its chain.

use super::chain::Chain;
use super::stood::Stood;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::opening::Revealed;
use record::effect::Held;
use record::fact::{FactRow, Stance};
use record::state::VersionRow;
use std::collections::BTreeMap;

/// The chain of `unit` from its version rows and fact rows: each version with the state the chain holds at it, folded on the values the
/// rows hold (`Held`), and each fact held shown opened where `revealed` opened the row that asserted it.
///
/// # Errors
/// `FactOutsideVersion` for a fact row whose transaction made no version of the unit.
pub(super) fn chain_of(unit: Uuid, mut versions: Vec<VersionRow<Marked>>, facts: &[FactRow<Marked>], revealed: &Revealed) -> Result<Chain, Refusal> {
    versions.sort_by_key(VersionRow::<Marked>::version);
    let numbered: BTreeMap<Uuid, i64> = versions.iter().map(|row| (row.tx(), row.version())).collect();
    let mut lined: Vec<(i64, i64, &FactRow<Marked>)> = Vec::with_capacity(facts.len());
    for fact in facts {
        let number = *numbered.get(&fact.tx()).ok_or(Refusal::FactOutsideVersion)?;
        lined.push((number, fact.line(), fact));
    }
    lined.sort_by_key(|(number, line, _fact)| (*number, *line));
    let mut remaining = lined.into_iter().peekable();
    let mut held: BTreeMap<Uuid, (Held, Uuid)> = BTreeMap::new();
    let mut stood = Vec::with_capacity(versions.len());
    for version in &versions {
        while let Some((_number, _line, fact)) = remaining.next_if(|(number, _line, _fact)| *number <= version.version()) {
            let (before, asserted_by) = match held.get(&fact.attribute()) {
                Some((before, by)) => (before.clone(), *by),
                None => (Held::Never, fact.tx()),
            };
            let after = before.after(fact.stance(), fact.value());
            let by = match fact.stance() {
                Stance::Assert => fact.tx(),
                Stance::Retract => asserted_by,
            };
            let _before = held.insert(fact.attribute(), (after, by));
        }
        let mut state = BTreeMap::new();
        for (attribute, (holds, by)) in &held {
            match holds {
                Held::Asserted(value) => {
                    let shown = match revealed.value(*by, *attribute) {
                        Some(opened) => opened.clone(),
                        None => value.clone(),
                    };
                    let _first = state.insert(*attribute, shown);
                }
                Held::Never | Held::Retracted => {}
            }
        }
        stood.push(Stood { version: version.version(), transaction: version.tx(), time: version.time(), facts: state });
    }
    Ok(Chain { unit, versions: stood })
}
