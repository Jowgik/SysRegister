//! A span made of two facts' values.

use super::context::Context;
use super::span_type::SpanType;
use crate::refusal::Refusal;
use crate::span::{AmountSpan, TimeSpan};
use crate::value::Value;
use base::fact::FactType;

impl Context<'_> {
    pub(super) const fn point(span: &SpanType) -> FactType {
        match span {
            SpanType::Time => FactType::Time,
            SpanType::Amount => FactType::Amount,
        }
    }

    pub(super) fn span_of(span: &SpanType, from: &Value, to: &Value) -> Result<Value, Refusal> {
        let (from, to) = (*from.int()?, *to.int()?);
        match span {
            SpanType::Time => Ok(Value::TimeSpan(TimeSpan::new(from, to)?)),
            SpanType::Amount => Ok(Value::AmountSpan(AmountSpan::new(from, to)?)),
        }
    }
}
