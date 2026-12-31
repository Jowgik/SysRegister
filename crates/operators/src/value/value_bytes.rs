//! A stated value's form in a rule's bytes.

use super::operand_value::{Value, ValueCase};
use crate::refusal::Refusal;
use crate::span::{AmountSpan, Ranged, TimeSpan};
use base::codec::{Part, Put, Take};
use base::fact::FactValue;

/// A stated value as a rule's bytes hold it: its case number, then a fact's value (`FactValue`), an id, or a span's start and end.
impl Part for Value {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.number(self.number());
        match self {
            Self::Fact(held) => held.put(put),
            Self::Id(held) => put.id(*held),
            Self::TimeSpan(held) => {
                put.number(held.start());
                put.number(held.end());
            }
            Self::AmountSpan(held) => {
                put.number(held.start());
                put.number(held.end());
            }
        }
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        match ValueCase::taken::<T>(take.number()?)? {
            ValueCase::Fact => Ok(Self::fact(FactValue::take(take)?)),
            ValueCase::Id => Self::id(take.id()?),
            ValueCase::TimeSpan => Ok(Self::time_span(TimeSpan::new(take.number()?, take.number()?)?)),
            ValueCase::AmountSpan => Ok(Self::amount_span(AmountSpan::new(take.number()?, take.number()?)?)),
        }
    }
}
