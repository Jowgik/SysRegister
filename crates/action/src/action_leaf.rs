//! The leaf of an action.

use crate::action_unit::Action;
use crate::fields::Fields;
use crate::refusal::Refusal;
use base::fact::Fact;
use base::leaf::{Domain, Field};
use record::refusal::Refusal as RecordRefusal;

impl<M> Action<M> {
    /// The one formula of the action's leaf: its fields in a fixed order, the kind and version it is realized under (design.md 4.7), the
    /// count of facts, then every fact's fields in attribute order.
    pub(crate) fn leaf_of(own: &Fields, facts: &[Fact]) -> Result<[u8; 32], Refusal> {
        // Every field named, with no rest pattern: a field added to the action's fields does not compile until the leaf names it.
        let Fields { wall, id, trigger, node, time, transaction, under } = own;
        let (wall, id, trigger, node, time, transaction) = (*wall, *id, *trigger, *node, *time, *transaction);
        let mut fields = vec![
            Field::Id(wall),
            Field::Id(id),
            Field::Id(trigger),
            Field::Id(node),
            Field::Time(time),
            Field::Id(transaction),
        ];
        fields.extend(under.fields());
        let count = i64::try_from(facts.len()).map_err(|_beyond| RecordRefusal::CountOverflow)?;
        fields.push(Field::Int(count));
        for fact in facts {
            fields.extend(fact.fields());
        }
        Ok(Domain::Action.leaf(&fields)?)
    }
}
