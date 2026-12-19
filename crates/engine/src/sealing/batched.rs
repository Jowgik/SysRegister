//! The commits of one batch as the verifier reads them back.

use super::changes::Changes;

/// The commits of one batch as the verifier reads them back: the root their blocks hold, their numbers in order, and the one the
/// batch's path is named with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batched {
    pub(super) root: [u8; 32],
    pub(super) commits: Vec<i64>,
    pub(super) named: i64,
    pub(super) changes: Changes,
}

impl Batched {
    /// A run that begins with the commit `number`, whose block holds `root`.
    pub(super) fn sealed(number: i64, root: [u8; 32], changes: Changes) -> Self {
        Self { root, commits: vec![number], named: number, changes }
    }

    /// The run with one more commit, `number`, sealed under its root: the path is named with it when it made a version, or
    /// when no commit of the run did.
    pub(super) fn seal(&mut self, number: i64, changes: Changes) {
        if !changes.units.is_empty() || self.changes.units.is_empty() {
            self.named = number;
        }
        self.commits.push(number);
        self.changes.absorb(changes);
    }

    /// The run with the changes of transactions no block names, between its commits.
    pub(super) fn absorb(&mut self, between: Changes) {
        self.changes.absorb(between);
    }
}
