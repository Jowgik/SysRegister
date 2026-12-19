//! Makes the holdings of a wall from its paths.

use super::derived::Derived;
use super::grouped::{Grouped, grouped_of};
use super::rows::Rows;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use record::line::Lines;
use record::path::{Nets, Path};
use record::refusal::Refusal as RecordRefusal;
use record::start::Start;
use record::state::VersionRow;
use record::value::HoldingRow;
use record::value::{Holding, Holdings, Sides};
use std::collections::{BTreeMap, HashMap};
use transaction::Header;
use transaction::path::Row;

impl Rows {
    /// The holding rows of every transaction as its paths make them, the one source (design.md, principle 4): the nets of
    /// the transaction's stored paths, each unit's holding before it as its own earlier version left it, and the unit's own
    /// sides, through the one function the writer derives them by (`Holdings::of`), so the seal never takes a stored
    /// holding row for the holding a path made. The holding a unit had before a transaction is the one its previous
    /// version's rows state; those rows are held to their own paths when that version is recomputed. A transaction whose
    /// paths the record unit refuses is named with its refusal.
    pub(super) fn derive_holdings(
        headers: &[Header<crate::cause::Cause, Read>],
        starts: &[Start<Read>],
        versions: &[VersionRow<Read>],
        paths: &HashMap<Uuid, Vec<Row<Read>>>,
        stored: &HashMap<(Uuid, Uuid), Vec<HoldingRow<Read>>>,
    ) -> Result<Derived, Refusal> {
        let sides: BTreeMap<Uuid, Sides> = starts.iter().map(|start| (start.unit(), start.sides())).collect();
        let mut ordered: Vec<&VersionRow<Read>> = versions.iter().collect();
        VersionRow::<Read>::in_sealed_order(&mut ordered);
        let mut running: BTreeMap<(Uuid, Uuid), Holding> = BTreeMap::new();
        // Every transaction is seeded: one that made no version of a unit had no holding before it.
        let mut before: HashMap<Uuid, BTreeMap<(Uuid, Uuid), Holding>> = headers.iter().map(|header| (header.id(), BTreeMap::new())).collect();
        let mut refused = HashMap::new();
        for row in ordered {
            let own: Vec<((Uuid, Uuid), Holding)> =
                running.range((row.unit(), Uuid::nil())..=(row.unit(), Uuid::max())).map(|(key, held)| (*key, held.clone())).collect();
            match before.get_mut(&row.tx()) {
                Some(seen) => seen.extend(own),
                None => {
                    let _first = before.insert(row.tx(), own.into_iter().collect());
                }
            }
            for held in stored.under(&(row.tx(), row.unit()))? {
                match sides.get(&row.unit()).ok_or(RecordRefusal::UnitUnknown).and_then(|own| held.holding(own)) {
                    Ok(holding) => {
                        let _earlier = running.insert((row.unit(), held.measure()), holding);
                    }
                    Err(refusal) => {
                        let _first = refused.insert(row.tx(), refusal);
                    }
                }
            }
        }
        let mut derived = grouped_of(versions.iter().map(|row| (row.tx(), row.unit())), Vec::new(), |row: &HoldingRow<Read>| (row.tx(), row.unit()));
        for header in headers {
            let tx = header.id();
            let own: Vec<Path> = paths.under(&tx)?.iter().cloned().map(Row::<Read>::into_path).collect();
            let held = before.get(&tx).ok_or(Refusal::GroupKeyUnexpected)?;
            let made = Nets::of(header.wall(), tx, &own)
                .and_then(|nets| Holdings::of(&nets, &sides, held, &mut Lines::begin()));
            match made {
                Ok(whole) => {
                    for (unit, rows) in whole.by_unit() {
                        derived.add((tx, unit), rows.iter().map(|row| row.kept()));
                    }
                }
                Err(refusal) => {
                    let _first = refused.insert(tx, refusal);
                }
            }
        }
        Ok(Derived { holdings: derived, refused })
    }
}
