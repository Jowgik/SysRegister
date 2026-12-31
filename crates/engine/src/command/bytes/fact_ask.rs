//! The stored form of a fact asked of a unit or a node.

use crate::command::bytes::slot::Slot;
use crate::command::changing::Changed;
use crate::command::fact_ask::FactAsk;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};
use base::fact::FactValue;
use record::fact::Stance;

/// One asked fact of `holder`, a unit or a node, its value written by `sealer`: the attribute, its value, and whether it is asserted.
///
/// # Errors
/// The sealer's refusal of a value it cannot seal.
pub(super) fn put_fact_ask<S>(holder: Changed, fact: &FactAsk, put: &mut Vec<u8>, sealer: &mut S) -> Result<(), Refusal>
where
    S: FnMut(Slot<'_>, &FactValue, &mut Vec<u8>) -> Result<(), Refusal>,
{
    put.id(fact.attribute());
    sealer(Slot::Stated(holder, fact.attribute()), fact.value(), put)?;
    put.number(fact.stance().number());
    Ok(())
}

impl Part for FactAsk {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.id(self.attribute());
        self.value().put(put);
        put.number(self.stance().number());
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        Ok(Self::new(take.id()?, FactValue::take(take)?, Stance::from_number(take.number()?)?))
    }
}
