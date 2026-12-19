//! The limits of a declaration, one case per fact type.

use super::allowed::Allowed;
use super::choices::Choices;
use super::class::Class;
use super::decimal_limits::DecimalLimits;
use super::span::Span;
use super::text_limits::TextLimits;
use base::decimal::Scale;
use base::fact::FactType;
use std::collections::BTreeSet;

/// The limits of a declaration, one case per fact type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Limits {
    /// The earliest and the latest time.
    Time(Span),
    /// The least and the most amount.
    Amount(Span),
    /// The values a yes/no allows.
    YesNo(Allowed),
    /// The format, the length and the allowed values of a text.
    Text(TextLimits),
    /// The length of bytes.
    Bytes(Span),
    /// The least and the most number.
    Number(Span),
    /// The scale and the least and the most whole units of a decimal.
    Decimal(DecimalLimits),
}

/// What a fact type's limits hold beyond the fact type and the span: the one statement of which part each fact type holds
/// (`Limits::parts`), which every medium a declaration is written in writes from: the declaration's hash fields
/// (`FactDeclaration::fields`), the row's cells (`FactDeclarationRow::cells`) and a stored command's bytes (`Limits::put`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parts<'a> {
    /// A time, an amount, a yes/no, bytes or a number: the span alone.
    Spanned,
    /// A decimal: the scale every value holds.
    Scaled(Scale),
    /// A text: its format and the values it may take.
    Formatted(&'a BTreeSet<Class>, &'a Choices),
}

impl Limits {
    /// What the limits hold beyond the fact type and the span, by their fact type: the one match of that table.
    #[must_use]
    pub fn parts(&self) -> Parts<'_> {
        match self {
            Self::Time(_) | Self::Amount(_) | Self::YesNo(_) | Self::Bytes(_) | Self::Number(_) => Parts::Spanned,
            Self::Decimal(decimal) => Parts::Scaled(decimal.scale.clone()),
            Self::Text(text) => Parts::Formatted(&text.format, &text.choices),
        }
    }

    /// The fact type the limits are of.
    #[must_use]
    pub const fn fact_type(&self) -> FactType {
        match self {
            Self::Time(_) => FactType::Time,
            Self::Amount(_) => FactType::Amount,
            Self::YesNo(_) => FactType::YesNo,
            Self::Text(_) => FactType::Text,
            Self::Bytes(_) => FactType::Bytes,
            Self::Number(_) => FactType::Number,
            Self::Decimal(_) => FactType::Decimal,
        }
    }

    /// The low and the high limit, as the store takes them.
    #[must_use]
    pub const fn span(&self) -> (i64, i64) {
        match self {
            Self::Time(span) => (span.least, span.most),
            Self::Amount(span) => (span.least, span.most),
            Self::YesNo(allowed) => allowed.span(),
            Self::Text(text) => (text.length.least, text.length.most),
            Self::Bytes(span) | Self::Number(span) => (span.least, span.most),
            Self::Decimal(decimal) => (decimal.units.least, decimal.units.most),
        }
    }
}
