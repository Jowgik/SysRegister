//! Makes each unit's chain again from the stored rows.

use super::whole::Memory;
use base::id::Uuid;
use base::mark::Read;
use record::fact::FactRow;
use record::refusal::Refusal as RecordRefusal;
use record::state::{Change as VersionChange, Last, Version, VersionRow};
use record::value::HoldingRow;
use std::collections::BTreeMap;

/// A stored version with the fact rows and the holding rows of its unit and transaction: what its chain is made again from.
#[derive(Debug)]
pub struct Stated {
    version: VersionRow<Read>,
    facts: Vec<FactRow<Read>>,
    holdings: Vec<HoldingRow<Read>>,
}

impl Memory {
    /// Each unit's chain made again from version 1, every stored version held to the one before it with its own fact and
    /// holding rows in line order (`VersionRow::held`): the last version of each unit, or the refusal of the first of its
    /// versions that is not of its chain. A unit with a refusal has no last version a new one follows: a command that would
    /// version it is refused with that refusal.
    pub(super) fn chains(versions: Vec<VersionRow<Read>>, facts: Vec<FactRow<Read>>, holdings: Vec<HoldingRow<Read>>, unders: &BTreeMap<Uuid, record::start::Under>) -> BTreeMap<Uuid, Result<Version, RecordRefusal>> {
        // Each version by its unit and transaction, the key its fact and holding rows state; a row whose unit made no version in its
        // transaction is of no chain, and its unit's chain is refused with `VersionNotOfItsChain`.
        let mut by_tx: BTreeMap<(Uuid, Uuid), Stated> =
            versions.into_iter().map(|row| ((row.unit(), row.tx()), Stated { version: row, facts: Vec::new(), holdings: Vec::new() })).collect();
        let mut held: BTreeMap<Uuid, Result<Version, RecordRefusal>> = BTreeMap::new();
        for fact in facts {
            match by_tx.get_mut(&(fact.unit(), fact.tx())) {
                Some(stated) => stated.facts.push(fact),
                None => {
                    let _broken = held.insert(fact.unit(), Err(RecordRefusal::VersionNotOfItsChain));
                }
            }
        }
        for holding in holdings {
            match by_tx.get_mut(&(holding.unit(), holding.tx())) {
                Some(stated) => stated.holdings.push(holding),
                None => {
                    let _broken = held.insert(holding.unit(), Err(RecordRefusal::VersionNotOfItsChain));
                }
            }
        }
        let rows: BTreeMap<(Uuid, i64), Stated> = by_tx.into_values().map(|stated| ((stated.version.unit(), stated.version.version()), stated)).collect();
        for ((unit, _number), Stated { version: row, facts: mut own_facts, holdings: mut own_holdings }) in rows {
            let last = match held.get(&unit) {
                Some(Ok(version)) => Last::Was(version.clone()),
                Some(Err(_broken)) => continue,
                None => Last::Never,
            };
            own_facts.sort_by_key(FactRow::<Read>::line);
            own_holdings.sort_by_key(HoldingRow::<Read>::line);
            let changes: Vec<VersionChange<Read>> = own_facts.into_iter().map(VersionChange::Fact).chain(own_holdings.into_iter().map(VersionChange::Holding)).collect();
            let chained = match unders.get(&unit) {
                Some(under) => row.changes(changes).and_then(|stored| row.held(&last, &stored.under(under))),
                None => Err(RecordRefusal::UnitUnknown),
            };
            let _earlier = held.insert(unit, chained);
        }
        held
    }
}
