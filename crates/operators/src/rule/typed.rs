//! A stored fact's value, held to its declared type.

use super::context::Context;
use crate::refusal::Refusal;
use crate::value::Value;
use base::fact::{Fact, FactType};

impl Context<'_> {
    pub(super) fn value_of(fact: &Fact, fact_type: FactType) -> Result<Value, Refusal> {
        match fact.fact_type() == fact_type {
            false => Err(Refusal::FactTypeWrong),
            true => Ok(Value::Fact(fact.value().clone())),
        }
    }
}
