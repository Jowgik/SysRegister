//! The rows no commit of the wall reaches.

use super::lost::Carried;
use super::reach::Reach;
use super::reached::Reached;
use super::rows::Rows;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use seal::table::Table as SealTable;
use seal::verify::Finding;
use std::collections::{BTreeSet, HashSet};
use transaction::Header;

/// Who claims a row's key in the verification: a commit of the wall, no commit, or, for a repeat's row, its own block, which
/// names it or names it not sealed (`Rows::repeats_unsealed`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Claimed {
    /// A commit of the wall holds the key.
    ByCommit,
    /// No commit of the wall holds the key: the row is an orphan.
    ByNone,
    /// A repeat's own block, never an act's commit.
    OwnBlock,
}

impl Rows {
    /// The rows no commit reaches, each named by its table and the key it carries that no commit has (design.md E5; the verifier
    /// counts what each table holds against what the commits reach). A row its unit could not read counts the same way when its
    /// key is no commit's, and a path of the wall's root under a transaction of no commit is named by that transaction.
    pub(super) fn orphans(&self) -> BTreeSet<Finding<Refusal>> {
        let txs: HashSet<Uuid> = self.headers.iter().map(Header::<crate::cause::Cause, Read>::id).collect();
        let triggers: HashSet<Uuid> = self.headers.iter().map(Header::<crate::cause::Cause, Read>::trigger).collect();
        let actions: HashSet<Uuid> = self.actions.values().flatten().map(action::Row::<Read>::id).collect();
        let nodes: HashSet<Uuid> = self.node_versions_by_transaction.values().flat_map(|rows| Reach::begun(rows)).collect();
        let claim = |held: bool| if held { Claimed::ByCommit } else { Claimed::ByNone };
        let known = |reached: Reached, key: &Uuid| match reached {
            Reached::Transaction => claim(txs.contains(key)),
            Reached::Trigger => claim(triggers.contains(key)),
            Reached::Action => claim(actions.contains(key)),
            Reached::Node => claim(nodes.contains(key)),
            Reached::Repeat => Claimed::OwnBlock,
        };
        let mut found = BTreeSet::new();
        let mut name = |table: SealTable, key: Uuid| {
            let _new = found.insert(Finding::<Refusal>::RowOrphaned { table, key });
        };
        for (table, covering) in &self.covered {
            for key in covering.leaves.keys() {
                match known(covering.reached.clone(), key) {
                    Claimed::ByNone => name(table.clone(), *key),
                    Claimed::ByCommit | Claimed::OwnBlock => {}
                }
            }
        }
        for tx in self.paths.keys().filter(|tx| !txs.contains(tx)) {
            name(SealTable::Transactions, *tx);
        }
        for tx in self.by_transaction.keys().filter(|tx| !txs.contains(tx)) {
            name(SealTable::UnitVersions, *tx);
        }
        for tx in self.memberships.keys().filter(|tx| !txs.contains(tx)) {
            name(SealTable::Memberships, *tx);
        }
        for tx in self.actions.keys().filter(|tx| !txs.contains(tx)) {
            name(SealTable::Actions, *tx);
        }
        for tx in self.node_versions_by_transaction.keys().filter(|tx| !txs.contains(tx)) {
            name(SealTable::NodeVersions, *tx);
        }
        let versioned: HashSet<(Uuid, Uuid)> = self.by_transaction.values().flatten().map(|row| (row.tx(), row.unit())).collect();
        for (tx, unit) in self.facts.keys().chain(self.holdings.keys()) {
            if !txs.contains(tx) {
                name(SealTable::UnitVersions, *tx);
            } else if !versioned.contains(&(*tx, *unit)) {
                name(SealTable::UnitVersions, *unit);
            }
        }
        for id in self.triggers.keys().filter(|id| !triggers.contains(id)) {
            name(SealTable::Triggers, *id);
        }
        for id in self.trigger_facts.keys().filter(|id| !triggers.contains(id)) {
            name(SealTable::TriggerFacts, *id);
        }
        for id in self.nodes.keys().filter(|id| !nodes.contains(id)) {
            name(SealTable::Nodes, *id);
        }
        for id in self.action_facts.keys().filter(|id| !actions.contains(id)) {
            name(SealTable::ActionFacts, *id);
        }
        let mut unreadable = Vec::new();
        for gone in &self.lost {
            match &gone.key {
                Carried::Key(key) => match known(gone.reached.clone(), key) {
                    Claimed::ByNone => name(gone.table.clone(), *key),
                    Claimed::ByCommit | Claimed::OwnBlock => {}
                },
                Carried::Unreadable(key) => unreadable.push(Finding::<Refusal>::RowKeyUnreadable { table: gone.table.clone(), refusal: gone.refusal.clone(), key: key.clone() }),
            }
        }
        found.extend(unreadable);
        // A path of the wall's root stored under a transaction the wall does not hold: no commit of the wall made it.
        for tx in self.wall_paths.keys().filter(|tx| !txs.contains(tx)) {
            let _new = found.insert(Finding::<Refusal>::WallPathOrphaned { transaction: *tx });
        }
        for refusal in &self.wall_paths_unread {
            let _new = found.insert(Finding::<Refusal>::WallPathUnreadable { refusal: refusal.clone() });
        }
        found
    }
}
