//! The bytes of a fact in a body.

use super::part::Part;
use super::put::Put;
use super::take::Take;
use crate::fact::{Fact, FactType, FactValue};
use crate::refusal::Refusal;

/// A value: its fact type's number, then its bytes with their count.
impl Part for FactValue {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.number(self.fact_type().number());
        put.bytes(&self.encode());
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let fact_type = FactType::from_number(take.number()?)?;
        Self::decode_by::<T>(&fact_type, take.bytes()?)
    }
}

/// A fact: its attribute, then its value.
impl Part for Fact {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.id(self.attribute());
        self.value().put(put);
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        Ok(Self::of(take.id()?, FactValue::take(take)?))
    }
}
