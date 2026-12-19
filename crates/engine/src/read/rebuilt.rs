//! Rebuilds a unit's state from its rows.

use super::chosen::Chosen;
use super::state::State;
use crate::refusal::Refusal;
use base::id::Uuid;
use record::effect::Held as FactHeld;
use record::refusal::Refusal as RecordRefusal;
use std::collections::BTreeMap;

impl State {
    /// The state of the unit of `chosen` at its version, from `versions`, the unit's chain (it may run past the version), and the
    /// `facts` and `holdings` its versions' transactions wrote. A row of a version after the chosen one is not applied.
    ///
    /// # Errors
    /// `VersionOfAnotherUnit` for a version of another unit or wall; `RowForeign` for a fact or a holding of another wall or unit,
    /// or of a transaction no version names; `AmountOverflow` when a holding's net leaves 64 bits.
    pub fn rebuilt(
        chosen: &Chosen<'_>,
        versions: &[record::state::VersionRow<base::mark::Read>],
        facts: &[record::fact::FactRow<base::mark::Read>],
        holdings: &[record::value::HoldingRow<base::mark::Read>],
    ) -> Result<Self, Refusal> {
        let at = chosen.version;
        let mut numbered: BTreeMap<Uuid, i64> = BTreeMap::new();
        for row in versions {
            if row.wall() != at.wall() || row.unit() != at.unit() {
                return Err(Refusal::Record(RecordRefusal::VersionOfAnotherUnit));
            }
            let _once = numbered.insert(row.tx(), row.version());
        }
        let in_prefix = |wall: Uuid, unit: Uuid, tx: Uuid| -> Result<Option<i64>, Refusal> {
            if wall != at.wall() || unit != at.unit() {
                return Err(Refusal::Record(RecordRefusal::RowForeign));
            }
            match numbered.get(&tx) {
                Some(number) if *number <= at.version() => Ok(Some(*number)),
                Some(_after) => Ok(None),
                None => Err(Refusal::Record(RecordRefusal::RowForeign)),
            }
        };
        let mut lined: Vec<(i64, i64, &record::fact::FactRow<base::mark::Read>)> = Vec::with_capacity(facts.len());
        for fact in facts {
            if let Some(number) = in_prefix(fact.wall(), fact.unit(), fact.tx())? {
                lined.push((number, fact.line(), fact));
            }
        }
        lined.sort_by_key(|(number, line, _fact)| (*number, *line));
        let mut held: BTreeMap<Uuid, FactHeld> = BTreeMap::new();
        for (_number, _line, fact) in lined {
            let after = match held.get(&fact.attribute()) {
                Some(before) => before.after(fact.stance(), fact.value()),
                None => FactHeld::Never.after(fact.stance(), fact.value()),
            };
            let _before = held.insert(fact.attribute(), after);
        }
        let mut stated = BTreeMap::new();
        for (attribute, holds) in held {
            match holds {
                FactHeld::Asserted(value) => {
                    let _first = stated.insert(attribute, value);
                }
                FactHeld::Never | FactHeld::Retracted => {}
            }
        }
        let mut nets: BTreeMap<Uuid, i64> = BTreeMap::new();
        for holding in holdings {
            if in_prefix(holding.wall(), holding.unit(), holding.tx())?.is_some() {
                let net = match nets.get(&holding.measure()) {
                    Some(before) => before.checked_add(holding.amount()).ok_or(Refusal::Record(RecordRefusal::AmountOverflow))?,
                    None => holding.amount(),
                };
                let _before = nets.insert(holding.measure(), net);
            }
        }
        Ok(Self { facts: stated, holdings: nets })
    }
}
