//! Holds the units a wall's refused moves name to the wall's log of them.

use crate::refusal::Refusal;
use crate::refusal_units::log::{LOGGED, RefusalLog, UnitRows};
use base::id::Uuid;
use seal::publish::Publication;
use seal::verify::{Finding, Observed};
use std::collections::{BTreeMap, BTreeSet};

/// The refused moves of a wall, as its verification hands them to the log.
#[derive(Debug)]
pub struct RefusedMoves {
    /// The number of the wall's block that seals each act of the wall.
    pub(crate) commits: BTreeMap<Uuid, i64>,
    /// The refusals whose cause names units.
    pub(crate) naming: BTreeSet<Uuid>,
}

impl RefusedMoves {
    /// The finding `named` makes of the commit that seals the refusal `tx`, or the row named by its key when no block of the wall seals it.
    fn placed(&self, tx: Uuid, named: impl Fn(i64) -> Finding<Refusal>) -> Finding<Refusal> {
        match self.commits.get(&tx) {
            Some(commit) => named(*commit),
            None => Finding::RowOrphaned { table: LOGGED, key: tx },
        }
    }
}

impl RefusalLog {
    /// What the log finds wrong of the units `rows` hold, compared with `publication`, the last head the sealer signed of the log. Each
    /// finding is told of the wall's own commit that seals the refusal, so the audit holds out that act as for any row of it. A log that
    /// does not hold together, a cut end among it, cannot say which refusals it counted: each refused move with no unit row then has units
    /// the seal cannot prove (`RowUnverifiable`), and is never told as one recorded with none. Where no such refusal is left to name, the
    /// log is named by its own id.
    ///
    /// # Errors
    /// `OfAnotherWall` when `publication` is of another log; the seal's refusal of a hash or of a number.
    pub(crate) fn findings(&self, rows: &UnitRows, moves: &RefusedMoves, publication: &Publication) -> Result<BTreeSet<Finding<Refusal>>, Refusal> {
        let mut observed = Vec::with_capacity(self.sealed.len());
        let mut logged = BTreeSet::new();
        for (number, tx) in &self.sealed {
            let _once = logged.insert(*tx);
            let mut seen = Observed::<Refusal>::at(*number)?;
            for row in rows.read.get(tx).into_iter().flatten() {
                seen.leaf(LOGGED, row.leaf()?);
            }
            for (_tx, refused) in rows.refused.iter().filter(|(of, _refused)| of == tx) {
                seen.refused(LOGGED, refused.clone());
            }
            observed.push(seen);
        }
        let kept: BTreeSet<Uuid> = rows.read.keys().copied().chain(rows.refused.iter().map(|(tx, _refused)| *tx)).collect();
        let unlogged: Vec<Uuid> = kept.difference(&logged).copied().collect();
        let mut found = BTreeSet::new();
        let mut whole = self.unreadable.is_empty();
        for finding in self.chain.verify(&observed, &unlogged, publication)?.findings() {
            match finding {
                Finding::RowChanged { commit, table: _ } => found.extend(self.told(moves, *commit, |commit| Finding::RowChanged { commit, table: LOGGED })),
                Finding::RowRemoved { commit, table: _ } => found.extend(self.told(moves, *commit, |commit| Finding::RowRemoved { commit, table: LOGGED })),
                Finding::RowAdded { commit, table: _ } => found.extend(self.told(moves, *commit, |commit| Finding::RowAdded { commit, table: LOGGED })),
                Finding::RowRefused { commit, table: _, refusal } => {
                    found.extend(self.told(moves, *commit, |commit| Finding::RowRefused { commit, table: LOGGED, refusal: refusal.clone() }));
                }
                Finding::TransactionNotSealed { transaction } => {
                    let _new = found.insert(moves.placed(*transaction, |commit| Finding::RowAdded { commit, table: LOGGED }));
                }
                Finding::BlockChanged { sequence: number } | Finding::RowUnverifiable { commit: number, table: _ } => {
                    whole = false;
                    found.extend(self.told(moves, *number, |commit| Finding::RowUnverifiable { commit, table: LOGGED }));
                }
                Finding::BlockRemoved { .. }
                | Finding::SequenceGap { .. }
                | Finding::TailRemoved { .. }
                | Finding::CommitNotSealed { .. }
                | Finding::RepeatNotSealed { .. }
                | Finding::MembershipRunBroken { .. }
                | Finding::RowOrphaned { .. }
                | Finding::RowKeyUnreadable { .. }
                | Finding::WallPathChanged { .. }
                | Finding::WallPathOrphaned { .. }
                | Finding::WallPathUnreadable { .. }
                | Finding::WallRootChanged { .. } => whole = false,
            }
        }
        if !whole {
            for tx in moves.naming.difference(&kept) {
                let _new = found.insert(moves.placed(*tx, |commit| Finding::RowUnverifiable { commit, table: LOGGED }));
            }
            if found.is_empty() {
                let _only = found.insert(Finding::RowOrphaned { table: LOGGED, key: self.chain.wall() });
            }
        }
        Ok(found)
    }

    /// The finding `named` makes of the refusal the log's block `number` seals: none for a number no stored block has.
    fn told(&self, moves: &RefusedMoves, number: i64, named: impl Fn(i64) -> Finding<Refusal>) -> Option<Finding<Refusal>> {
        self.sealed.get(&number).map(|tx| moves.placed(*tx, named))
    }
}
