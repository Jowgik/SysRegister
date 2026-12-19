//! The rows a node's version makes.

use crate::current::Current;
use crate::fact::{Checked, Statement};
use crate::fact_row::FactRow;
use crate::state::State;
use base::fact::Fact;
use base::mark::Read;
use std::marker::PhantomData;

impl<F: Checked, M> State<F, M> {
    /// The facts as rows of the node facts table, each as the store holds it.
    #[must_use]
    pub fn fact_rows(&self) -> Vec<FactRow<M>> {
        let row = &self.version;
        self.facts
            .iter()
            .map(|statement| FactRow { wall: row.wall, node: row.node, version: row.version, tx: row.tx, fact: statement.stored_fact(), stance: statement.stance(), mark: PhantomData })
            .collect()
    }

    /// The version as the store holds it once written, its facts as stored facts: what `assemble` gives back of its rows.
    #[must_use]
    pub fn stored_form(&self) -> State<Fact, Read> {
        State { version: self.version.kept(), facts: self.facts.iter().map(|statement| Statement::stored(statement.stored_fact(), statement.stance())).collect() }
    }
}

impl<F, M> State<F, M> {
    /// The node's current row once this version is written.
    #[must_use]
    pub const fn current(&self) -> Current<M> {
        Current { wall: self.version.wall, node: self.version.node, version: self.version.version, tx: self.version.tx, leaf: self.version.leaf, mark: PhantomData }
    }
}
