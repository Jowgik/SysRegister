//! Makes a transaction's changes of the wall's tree from its rows.

use super::changes::Changes;
use super::grouped::Grouped;
use super::observation::Remade;
use super::recomputed::Recomputed;
use super::recomputes::Recomputes;
use super::rows::Rows;
use crate::refusal::Refusal;
use crate::wall_path::PathRow;
use base::id::Uuid;
use base::mark::Read;
use std::collections::{BTreeMap, HashMap};

impl Rows {
    /// What the transaction `tx` changed of the wall's tree, as its rows give it: each unit it made a version of, by the leaf
    /// the version states (a unit of two versions in one transaction is a row added, named by its own finding; the tree takes
    /// the first), whether every such leaf recomputes, and the path nodes stored under it.
    pub(super) fn changes_of(&self, tx: Uuid, made: &HashMap<Uuid, Vec<Remade>>) -> Result<Changes, Refusal> {
        let mut whole = Recomputes::Every;
        let mut units: BTreeMap<Uuid, [u8; 32]> = BTreeMap::new();
        for Remade { unit, stored: stated, recomputed: observed } in made.under(&tx)? {
            match observed {
                Recomputed::To(leaf) if leaf == stated => {}
                Recomputed::To(_) | Recomputed::Refused(_) | Recomputed::Differs | Recomputed::Unanchored => whole = Recomputes::NotEvery,
            }
            let _first = units.entry(*unit).or_insert(*stated);
        }
        let mut stored: Vec<(i64, u128, [u8; 32])> = self.wall_paths.under(&tx)?.iter().map(PathRow::<Read>::node).collect();
        stored.sort_unstable();
        Ok(Changes { whole, units, stored })
    }
}
