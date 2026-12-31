//! The stored form of the facts a trigger, an action or a transaction states.

use crate::command::act_fact::{ActFact, ActFacts};
use crate::command::bytes::slot::Slot;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};
use base::fact::FactValue;

/// The facts a trigger, an action or a transaction states, each value written by `sealer`: the count, then each attribute and
/// value, in the order stated.
///
/// # Errors
/// The sealer's refusal of a value it cannot seal.
pub(super) fn put_act_facts<S>(facts: &ActFacts, put: &mut Vec<u8>, sealer: &mut S) -> Result<(), Refusal>
where
    S: FnMut(Slot<'_>, &FactValue, &mut Vec<u8>) -> Result<(), Refusal>,
{
    put.count(facts.stated().count());
    for fact in facts.stated() {
        put.id(fact.attribute());
        sealer(Slot::Act(fact.attribute()), fact.value(), put)?;
    }
    Ok(())
}

impl Part for ActFacts {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.count(self.stated().count());
        for fact in self.stated() {
            put.id(fact.attribute());
            fact.value().put(put);
        }
    }

    /// The facts stated, each added through `ActFacts::with`, the one door of a stated list: a count of none is `Unstated`, as
    /// `put` wrote it, and no empty `Stated` is made.
    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let mut facts = Self::Unstated;
        for _each in 0..take.count()? {
            facts = facts.with(ActFact::new(take.id()?, FactValue::take(take)?));
        }
        Ok(facts)
    }
}
