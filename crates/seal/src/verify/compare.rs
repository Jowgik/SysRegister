//! The check of one block against its rows.

use super::finding::Finding;
use super::observed::Observed;
use super::recount::{Following, Stated};
use crate::block::Stored;
use crate::leaves::Leaves;
use crate::refusal::Refusal;
use crate::tree::Tree;
use std::cmp::Ordering;

impl Stored {
    /// One block, whose head and place the walk found intact, against what the rows recompute to.
    pub(super) fn compare<R: Ord + Clone>(&self, observed: &Observed<R>, findings: &mut Vec<Finding<R>>) -> Result<(), Refusal> {
        let commit = self.sequence();
        for (table, entry) in self.entries() {
            let table = table.clone();
            let Some(recount) = observed.tables.get(&table) else {
                findings.push(Finding::RowRemoved { commit, table });
                continue;
            };
            findings.extend(recount.refused.iter().map(|refusal| Finding::RowRefused { commit, table: table.clone(), refusal: refusal.clone() }));
            if let Following::Removed = recount.following {
                findings.push(Finding::RowUnverifiable { commit, table });
                continue;
            }
            if !recount.refused.is_empty() {
                continue;
            }
            if let Stated::Other = recount.stated {
                findings.push(Finding::RowChanged { commit, table });
                continue;
            }
            let mut leaves = recount.leaves.iter().copied();
            let Some(first) = leaves.next() else {
                findings.push(Finding::RowRemoved { commit, table });
                continue;
            };
            let tree = Tree::build(&Leaves::of(first, leaves.collect()))?;
            match tree.size().cmp(&entry.count()) {
                Ordering::Less => findings.push(Finding::RowRemoved { commit, table }),
                Ordering::Greater => findings.push(Finding::RowAdded { commit, table }),
                Ordering::Equal => {
                    if tree.root() != entry.root() {
                        findings.push(Finding::RowChanged { commit, table });
                    }
                }
            }
        }
        for table in observed.tables.keys() {
            if self.entry(table).is_none() {
                findings.push(Finding::RowAdded { commit, table: table.clone() });
            }
        }
        Ok(())
    }
}
