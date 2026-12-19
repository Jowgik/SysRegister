//! The verifying of the chain with its rows.

use super::chain::Chain;
use super::compared::Compared;
use super::finding::Finding;
use super::observed::Observed;
use super::report::Report;
use super::walked::Walked;
use crate::block::Stored;
use crate::publish::Publication;
use crate::refusal::Refusal;
use crate::tip::Last;
use base::id::Uuid;
use std::collections::{HashMap, HashSet};

impl Chain {
    /// The chain and the rows: `verify_chain`, and each intact block compared with the leaves its commit's rows recompute
    /// to. `observed` is every commit the database holds rows for, by its number; a commit missing from it is a commit
    /// whose rows were removed. `unsealed` is every transaction the database holds rows for that no block names, each
    /// named not sealed by its id.
    ///
    /// # Errors
    /// `OfAnotherWall` when `publication` is of another wall; `ObservedCommitRepeated` when two observed commits share a
    /// number or a transaction is given twice; the abstract unit's refusal from a hash.
    pub fn verify<R: Ord + Clone>(&self, observed: &[Observed<R>], unsealed: &[Uuid], publication: &Publication) -> Result<Report<R>, Refusal> {
        let Walked { mut findings, changed, last } = self.walk(publication)?;
        let mut by_commit: HashMap<i64, &Observed<R>> = HashMap::with_capacity(observed.len());
        for rows in observed {
            if by_commit.insert(rows.commit(), rows).is_some() {
                return Err(Refusal::ObservedCommitRepeated);
            }
        }
        let numbered: HashSet<i64> = self.blocks.iter().map(Stored::sequence).collect();
        for block in &self.blocks {
            let sequence = block.sequence();
            if !changed.contains(&sequence) {
                match by_commit.get(&sequence) {
                    Some(rows) => block.compare(rows, &mut findings)?,
                    None => findings.extend(block.entries().keys().map(|table| Finding::RowRemoved { commit: sequence, table: table.clone() })),
                }
            }
        }
        for rows in observed {
            let commit = rows.commit();
            let removed = match last {
                Last::Nothing => false,
                Last::Sealed { sequence: top, .. } => commit < top,
            };
            let in_tail = match publication {
                Publication::Nothing => false,
                Publication::Latest(head) => commit <= head.sequence(),
            };
            if !numbered.contains(&commit) && !removed && !in_tail {
                findings.push(Finding::CommitNotSealed { commit });
            }
        }
        let mut named = HashSet::with_capacity(unsealed.len());
        for transaction in unsealed {
            if !named.insert(*transaction) {
                return Err(Refusal::ObservedCommitRepeated);
            }
            findings.push(Finding::TransactionNotSealed { transaction: *transaction });
        }
        Ok(Report { blocks: self.blocks.len(), commits: Compared::Commits(observed.len()), findings: Finding::ordered(findings) })
    }
}
