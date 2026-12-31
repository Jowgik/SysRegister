//! What the rows of one commit recompute to.

use super::recount::{Following, Recount, Stated};
use crate::refusal::Refusal;
use crate::sequence;
use crate::table::Table;
use crate::written::Written;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

/// The leaves the database's rows recompute to for one commit, as the engine hands them: the commit's number and, for
/// each table it holds rows in, what those rows give. A row the engine cannot recompute is stated as such, never given a
/// leaf of its own making.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observed<R> {
    commit: i64,
    pub(super) tables: BTreeMap<Table, Recount<R>>,
}

impl<R: Ord> Observed<R> {
    /// The rows of commit `commit`, each table's leaves as `written` holds them.
    ///
    /// # Errors
    /// `SequenceNotPositive` when the number is below 1.
    pub fn of(commit: i64, written: Written) -> Result<Self, Refusal> {
        let mut observed = Self::at(commit)?;
        for (table, leaves) in written.into_tables() {
            for leaf in leaves.iter() {
                observed.leaf(table.clone(), *leaf);
            }
        }
        Ok(observed)
    }

    /// Commit `commit`, before any of its rows is stated.
    ///
    /// # Errors
    /// `SequenceNotPositive` when the number is below 1.
    pub fn at(commit: i64) -> Result<Self, Refusal> {
        Ok(Self { commit: sequence::parse(commit)?, tables: BTreeMap::new() })
    }

    /// The rows of `table` stated so far: the first statement of a table opens it.
    fn recount(&mut self, table: Table) -> &mut Recount<R> {
        match self.tables.entry(table) {
            Entry::Occupied(held) => held.into_mut(),
            Entry::Vacant(first) => first.insert(Recount::none()),
        }
    }

    /// A row of `table` whose fields give `leaf`, after the rows stated before it.
    pub fn leaf(&mut self, table: Table, leaf: [u8; 32]) {
        self.recount(table).leaves.push(leaf);
    }

    /// A row of `table` that states another leaf than its fields give: the table is named changed whatever its count.
    pub fn differs(&mut self, table: Table) {
        self.recount(table).stated = Stated::Other;
    }

    /// A row of `table` whose fields its unit refuses with `refusal`: it gives no leaf.
    pub fn refused(&mut self, table: Table, refusal: R) {
        let _new = self.recount(table).refused.insert(refusal);
    }

    /// A row of `table` that follows a row that was removed: it gives no leaf, and the leaf it states is not taken.
    pub fn unverifiable(&mut self, table: Table) {
        self.recount(table).following = Following::Removed;
    }

    /// The commit.
    #[must_use]
    pub const fn commit(&self) -> i64 {
        self.commit
    }
}
