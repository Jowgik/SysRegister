//! The check of a stored action against its leaf.

use crate::action_row::Row;
use crate::action_unit::Action;
use crate::fields::Fields;
use crate::refusal::Refusal;
use base::fact::Fact;

impl<M> Row<M> {
    /// The row with the facts read from its fact rows, in any order, held to the rules of a new action and to its leaf.
    ///
    /// # Errors
    /// `FactAttributeRepeated`; `ActionLeafMismatch` when the stored leaf is not the leaf of its fields and its facts.
    pub fn assemble(self, facts: Vec<Fact>) -> Result<Action<M>, Refusal> {
        // Every field named, with no rest pattern: a field added to the row does not compile until the leaf it is held to
        // names it, as `cells` does.
        let Self { wall, id, trigger, node, time, transaction, under, stored, mark: _ } = self;
        let made = Action::<M>::made(Fields { wall, id, trigger, node, time, transaction, under }, Fact::in_order(facts)?)?;
        if made.leaf == stored { Ok(made) } else { Err(Refusal::ActionLeafMismatch) }
    }
}
