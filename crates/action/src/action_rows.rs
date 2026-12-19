//! The rows an action makes.

use crate::action_row::Row;
use crate::action_unit::Action;
use crate::fact::Row as FactRow;
use std::marker::PhantomData;

impl Action {
    /// Its row of the actions table.
    #[must_use]
    pub fn row(&self) -> Row {
        // Every field named, with no rest pattern: a field added to the action does not compile until its row names it.
        let Self { wall, id, trigger, node, time, transaction, under, facts: _written_as_their_own_rows, leaf, mark: _ } = self;
        Row { wall: *wall, id: *id, trigger: *trigger, node: *node, time: *time, transaction: *transaction, under: under.clone(), stored: *leaf, mark: PhantomData }
    }

    /// The facts as the rows of the action facts table.
    #[must_use]
    pub fn fact_rows(&self) -> Vec<FactRow<'_>> {
        self.facts.iter().map(|fact| FactRow::of(self.wall, self.id, fact)).collect()
    }
}
