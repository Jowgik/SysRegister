//! The value type an operand is declared to have.

use super::fold::Fold;
use super::operand::Operand;
use super::span_type::SpanType;
use crate::value::ValueType;
use base::fact::FactType;

impl Operand {
    /// The type this operand is, from its declaration alone.
    #[must_use]
    pub fn value_type(&self) -> ValueType {
        match self {
            Self::Fact { fact_type, .. } | Self::Fold { function: Fold::Sum | Fold::Minimum | Fold::Maximum, fact_type, .. } => ValueType::Fact(fact_type.clone()),
            Self::Identity(_) | Self::ActAgent | Self::AgentOfEarlier { .. } => ValueType::Id,
            Self::ActTime => ValueType::Fact(FactType::Time),
            Self::Constant(value) => value.value_type(),
            Self::Span { span: SpanType::Time, .. } => ValueType::TimeSpan,
            Self::Span { span: SpanType::Amount, .. } => ValueType::AmountSpan,
            Self::Bounds { low, .. } => low.value_type(),
            Self::Count(_) | Self::Fold { function: Fold::Distinct, .. } => ValueType::Fact(FactType::Number),
            Self::Present { .. } | Self::Check(_) | Self::Stated(_) => ValueType::Fact(FactType::YesNo),
            Self::Holding { .. } => ValueType::Fact(FactType::Amount),
        }
    }
}
