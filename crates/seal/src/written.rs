//! Written (founder-rulings.md#hash-and-seal, "1. per table"): the leaves one commit wrote, grouped by table. A commit
//! names at least one table, held by the type as `Leaves` holds its one leaf: the first table and the rest. Each table has
//! at least one leaf (`Leaves`): a table the commit did not write is absent, never a stand-in. The tables are read in
//! ascending order whatever order they were named in. The engine hands one of these to the seal for each commit it
//! applies, and again for each commit its rows recompute to when the seal is verified.

use crate::leaves::{Leaves, Listed};
use crate::refusal::Refusal;
use crate::table::Table;
use std::collections::BTreeMap;


/// The leaves a commit wrote in each table; at least one table, each table once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    first: Table,
    first_leaves: Leaves,
    rest: BTreeMap<Table, Leaves>,
}

impl Written {
    /// A commit that wrote `leaves` in `table`.
    #[must_use]
    pub const fn of(table: Table, leaves: Leaves) -> Self {
        Self { first: table, first_leaves: leaves, rest: BTreeMap::new() }
    }

    /// The same commit, with the leaves it wrote in one more table.
    ///
    /// # Errors
    /// `TableRepeated` when the commit already names `table`.
    pub fn and(mut self, table: Table, leaves: Leaves) -> Result<Self, Refusal> {
        if self.leaves_of(&table).is_some() {
            return Err(Refusal::TableRepeated);
        }
        let _absent = self.rest.insert(table, leaves);
        Ok(self)
    }

    /// The same commit, with the leaves it wrote in one more table when it wrote any: a table with none is absent from a
    /// commit, so an empty list adds nothing and is not an error.
    ///
    /// # Errors
    /// `TableRepeated` when the commit already names `table` and the list holds a leaf.
    pub fn listed(self, table: Table, leaves: Vec<[u8; 32]>) -> Result<Self, Refusal> {
        match Leaves::listed(leaves) {
            Listed::Empty => Ok(self),
            Listed::Leaves(listed) => self.and(table, listed),
        }
    }

    /// Each table with its leaves, tables in ascending order.
    #[must_use]
    pub fn tables(&self) -> BTreeMap<Table, &Leaves> {
        let mut all: BTreeMap<Table, &Leaves> = self.rest.iter().map(|(table, leaves)| (table.clone(), leaves)).collect();
        let _absent = all.insert(self.first.clone(), &self.first_leaves);
        all
    }

    /// Each table with its leaves, taken out of the commit, tables in ascending order.
    pub(crate) fn into_tables(self) -> BTreeMap<Table, Leaves> {
        let mut all = self.rest;
        let _absent = all.insert(self.first, self.first_leaves);
        all
    }

    /// The leaves written in `table`, when the commit wrote in it.
    #[must_use]
    pub fn leaves_of(&self, table: &Table) -> Option<&Leaves> {
        if *table == self.first { Some(&self.first_leaves) } else { self.rest.get(table) }
    }
}
