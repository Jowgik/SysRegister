//! Observes every commit of a wall as its rows recompute.

use super::blocks::Blocks;
use super::grouped::{Grouped, grouped_of};
use super::lost::{Carried, Lost};
use super::observation::{Observation, Remade};
use super::reach::Reach;
use super::reached::Reached;
use super::rows::Rows;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use seal::table::Table as SealTable;
use seal::verify::Observed;
use std::collections::BTreeMap;
use transaction::Header;

impl Rows {
    /// What a transaction's commit reaches, from its rows as stored.
    ///
    /// # Errors
    /// `GroupKeyUnexpected` for a transaction whose groups were not seeded.
    fn reach(&self, header: &Header<crate::cause::Cause, Read>) -> Result<Reach, Refusal> {
        let tx = header.id();
        Reach::of(header, self.actions.under(&tx)?, self.node_versions_by_transaction.under(&tx)?)
    }

    /// Every commit a block names that the database holds rows for, each with what its rows recompute to, numbered by its
    /// block; and every transaction the database holds that no block names, by its id, which has no number to compare.
    /// Each commit holds its transaction, so it always states a table; the tables with no row are absent.
    ///
    /// # Errors
    /// The seal's refusal of a commit number.
    pub(super) fn observed(&self, blocks: &Blocks) -> Result<Observation, Refusal> {
        let mut observed = Vec::with_capacity(self.headers.len());
        let mut unsealed = Vec::new();
        let mut made = grouped_of(self.headers.iter().map(Header::<crate::cause::Cause, Read>::id), Vec::<Remade>::new(), |remade| remade.unit);
        // The rows their unit refused to read whose key was read, by what they hang on and that key: each commit asks for its own,
        // and every key a commit or a repeat's block reaches is seeded.
        let mut reaches = BTreeMap::new();
        for header in &self.headers {
            let _first = reaches.insert(header.id(), self.reach(header)?);
        }
        let expected = reaches.values().flat_map(Reach::each).chain(blocks.repeats.keys().map(|trigger| (Reached::Repeat, *trigger)));
        let mut lost = grouped_of(expected, Vec::<&Lost>::new(), |gone| (gone.reached.clone(), Uuid::nil()));
        for gone in &self.lost {
            match gone.key {
                Carried::Key(key) => lost.add((gone.reached.clone(), key), [gone]),
                // A row whose key is unreadable hangs on no commit: `orphans` names it (`RowKeyUnreadable`), both refusals whole.
                Carried::Unreadable(_) => {}
            }
        }
        for header in &self.headers {
            let tx = header.id();
            let Some(commit) = blocks.sealing(tx) else {
                unsealed.push(tx);
                // The versions of a transaction no block names still stand in the wall root's tree, so they are recomputed for it
                // and told to no commit (`version_of`).
                for row in self.by_transaction.under(&tx)? {
                    let recomputed = self.version_of(row)?;
                    made.add(tx, [Remade { unit: row.unit(), stored: row.leaf(), recomputed }]);
                }
                continue;
            };
            let mut seen = Observed::<Refusal>::at(commit)?;
            self.transaction_into(header, &mut seen)?;
            for trigger in self.triggers.under(&header.trigger())? {
                self.trigger_into(trigger, &mut seen)?;
            }
            for row in self.by_transaction.under(&tx)? {
                let recomputed = self.version_into(row, &mut seen)?;
                made.add(tx, [Remade { unit: row.unit(), stored: row.leaf(), recomputed }]);
            }
            self.act_into(header, &mut seen)?;
            self.nodes_into(header, &mut seen)?;
            self.memberships_into(header, &mut seen)?;
            let reach = reaches.get(&tx).ok_or(Refusal::GroupKeyUnexpected)?;
            for at in reach.each() {
                for gone in lost.under(&at)? {
                    seen.refused(gone.table.clone(), gone.refusal.clone());
                }
            }
            for (table, covering) in &self.covered {
                let mut leaves = Vec::new();
                for key in reach.keys(&covering.reached) {
                    leaves.extend_from_slice(covering.leaves.under(&key)?);
                }
                leaves.sort_unstable();
                for leaf in leaves {
                    seen.leaf(table.clone(), leaf);
                }
            }
            observed.push(seen);
        }
        // A repeat's block holds its one row: the leaf its fields give, or the code of its unit's refusal to read it.
        for (trigger, commit) in &blocks.repeats {
            let mut seen = Observed::<Refusal>::at(*commit)?;
            for row in self.repeats.under(trigger)? {
                seen.leaf(SealTable::Repeats, row.leaf()?);
            }
            for gone in lost.under(&(Reached::Repeat, *trigger))? {
                seen.refused(gone.table.clone(), gone.refusal.clone());
            }
            observed.push(seen);
        }
        Ok(Observation { observed, unsealed, made })
    }
}
