//! What a value an operator takes is.

use super::value_type::ValueType;
use crate::refusal::Refusal;
use crate::span::{AmountSpan, TimeSpan};
use base::decimal::Decimal;
use base::fact::FactValue;
use base::id::{self, Uuid};

/// A value an operator takes. Outside this crate it is made only by its constructor: a fact's value already made by its own
/// parser, an id through the one check of an id, a span by its own constructor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// A fact's value.
    #[non_exhaustive]
    Fact(FactValue),
    /// An id.
    #[non_exhaustive]
    Id(Uuid),
    /// A span of time.
    #[non_exhaustive]
    TimeSpan(TimeSpan),
    /// A span of amounts.
    #[non_exhaustive]
    AmountSpan(AmountSpan),
}

// A stated value's number in a rule's bytes, given once and never moved.
base::numbered!(
    data Value, number, ValueCase, Refusal::ValueUnknown | SentValueUnknown,
    Value::Fact(_) = 1 as Fact, Value::Id(_) = 2 as Id, Value::TimeSpan(_) = 3 as TimeSpan, Value::AmountSpan(_) = 4 as AmountSpan,
);

impl Value {
    /// A fact's value, already made by its own parser (`FactValue::time`, `amount`, `number`, `decimal`, `yes_no`, `text`,
    /// `bytes`).
    #[must_use]
    pub const fn fact(value: FactValue) -> Self {
        Self::Fact(value)
    }

    /// An id, through the one check of an id.
    ///
    /// # Errors
    /// `Unit(IdNotVersion7)`.
    pub fn id(named: Uuid) -> Result<Self, Refusal> {
        Ok(Self::Id(id::from_bytes(*named.as_bytes()).map_err(Refusal::Unit)?))
    }

    /// A span of time, already made by its own constructor.
    #[must_use]
    pub const fn time_span(span: TimeSpan) -> Self {
        Self::TimeSpan(span)
    }

    /// A span of amounts, already made by its own constructor.
    #[must_use]
    pub const fn amount_span(span: AmountSpan) -> Self {
        Self::AmountSpan(span)
    }

    /// Which type this value is.
    #[must_use]
    pub const fn value_type(&self) -> ValueType {
        match self {
            Self::Fact(held) => ValueType::Fact(held.fact_type()),
            Self::Id(_) => ValueType::Id,
            Self::TimeSpan(_) => ValueType::TimeSpan,
            Self::AmountSpan(_) => ValueType::AmountSpan,
        }
    }

    pub(crate) const fn int(&self) -> Result<&i64, Refusal> {
        match self {
            Self::Fact(FactValue::Time { 0: held, .. } | FactValue::Amount { 0: held, .. } | FactValue::Number { 0: held, .. }) => Ok(held),
            Self::Fact(FactValue::YesNo { .. } | FactValue::Text { .. } | FactValue::Bytes { .. } | FactValue::Decimal { .. })
            | Self::Id(_)
            | Self::TimeSpan(_)
            | Self::AmountSpan(_) => Err(Refusal::OperandTypesDiffer),
        }
    }

    pub(crate) const fn decimal_held(&self) -> Result<&Decimal, Refusal> {
        match self {
            Self::Fact(FactValue::Decimal { 0: held, .. }) => Ok(held),
            Self::Fact(FactValue::Time { .. } | FactValue::Amount { .. } | FactValue::Number { .. } | FactValue::YesNo { .. } | FactValue::Text { .. } | FactValue::Bytes { .. })
            | Self::Id(_)
            | Self::TimeSpan(_)
            | Self::AmountSpan(_) => Err(Refusal::OperandTypesDiffer),
        }
    }

    pub(crate) const fn flag(&self) -> Result<&bool, Refusal> {
        match self {
            Self::Fact(FactValue::YesNo { 0: held, .. }) => Ok(held),
            Self::Fact(FactValue::Time { .. } | FactValue::Amount { .. } | FactValue::Number { .. } | FactValue::Decimal { .. } | FactValue::Text { .. } | FactValue::Bytes { .. })
            | Self::Id(_)
            | Self::TimeSpan(_)
            | Self::AmountSpan(_) => Err(Refusal::OperandTypesDiffer),
        }
    }

    pub(crate) fn text_held(&self) -> Result<&str, Refusal> {
        match self {
            Self::Fact(FactValue::Text { 0: held, .. }) => Ok(held.as_str()),
            Self::Fact(FactValue::Time { .. } | FactValue::Amount { .. } | FactValue::Number { .. } | FactValue::Decimal { .. } | FactValue::YesNo { .. } | FactValue::Bytes { .. })
            | Self::Id(_)
            | Self::TimeSpan(_)
            | Self::AmountSpan(_) => Err(Refusal::OperandTypesDiffer),
        }
    }

    pub(crate) fn bytes_held(&self) -> Result<&[u8], Refusal> {
        match self {
            Self::Fact(FactValue::Bytes { 0: held, .. }) => Ok(held.as_slice()),
            Self::Fact(FactValue::Time { .. } | FactValue::Amount { .. } | FactValue::Number { .. } | FactValue::Decimal { .. } | FactValue::YesNo { .. } | FactValue::Text { .. })
            | Self::Id(_)
            | Self::TimeSpan(_)
            | Self::AmountSpan(_) => Err(Refusal::OperandTypesDiffer),
        }
    }

    pub(crate) const fn id_held(&self) -> Result<&Uuid, Refusal> {
        match self {
            Self::Id(held) => Ok(held),
            Self::Fact(_) | Self::TimeSpan(_) | Self::AmountSpan(_) => Err(Refusal::OperandTypesDiffer),
        }
    }

    pub(crate) const fn times(&self) -> Result<&TimeSpan, Refusal> {
        match self {
            Self::TimeSpan(held) => Ok(held),
            Self::Fact(_) | Self::Id(_) | Self::AmountSpan(_) => Err(Refusal::OperandTypesDiffer),
        }
    }

    pub(crate) const fn amounts(&self) -> Result<&AmountSpan, Refusal> {
        match self {
            Self::AmountSpan(held) => Ok(held),
            Self::Fact(_) | Self::Id(_) | Self::TimeSpan(_) => Err(Refusal::OperandTypesDiffer),
        }
    }
}
