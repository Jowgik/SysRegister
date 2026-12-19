//! How an operator judges two values.

use super::operator::Operator;
use crate::compare::{Equatable, Logical, Ordered};
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::span::Ranged;
use crate::value::{Value, ValueType};
use base::fact::FactType;

/// How an operator judges each kind of value, and which operands it admits: written once, as the operator's own methods.
impl Operator {
    fn ordered_judge<T: Ordered + ?Sized>(&self, left: &T, right: &T) -> Result<Outcome, Refusal> {
        match self {
            Self::Equal => Ok(left.equal(right)),
            Self::NotEqual => Ok(left.not_equal(right)),
            Self::LessThan => Ok(left.less_than(right)),
            Self::LessThanOrEqual => Ok(left.less_than_or_equal(right)),
            Self::GreaterThan => Ok(left.greater_than(right)),
            Self::GreaterThanOrEqual => Ok(left.greater_than_or_equal(right)),
            Self::Between | Self::Overlaps | Self::Disjoint | Self::Contains | Self::Adjacent | Self::Implies => Err(Refusal::OperatorNotForType),
        }
    }

    fn logical_judge(&self, left: bool, right: bool) -> Result<Outcome, Refusal> {
        match self {
            Self::Implies => Ok(left.implies(right)),
            Self::Equal | Self::NotEqual => self.equal_judge(&left, &right),
            Self::LessThan
            | Self::LessThanOrEqual
            | Self::GreaterThan
            | Self::GreaterThanOrEqual
            | Self::Between
            | Self::Overlaps
            | Self::Disjoint
            | Self::Contains
            | Self::Adjacent => Err(Refusal::OperatorNotForType),
        }
    }

    fn equal_judge<T: Equatable + ?Sized>(&self, left: &T, right: &T) -> Result<Outcome, Refusal> {
        match self {
            Self::Equal => Ok(left.equal(right)),
            Self::NotEqual => Ok(left.not_equal(right)),
            Self::LessThan
            | Self::LessThanOrEqual
            | Self::GreaterThan
            | Self::GreaterThanOrEqual
            | Self::Between
            | Self::Overlaps
            | Self::Disjoint
            | Self::Contains
            | Self::Adjacent
            | Self::Implies => Err(Refusal::OperatorNotForType),
        }
    }

    fn span_judge<R: Ranged>(&self, left: &R, right: &R) -> Result<Outcome, Refusal> {
        match self {
            Self::Equal => Ok(left.equal(right)),
            Self::NotEqual => Ok(left.not_equal(right)),
            Self::Overlaps => Ok(left.overlaps(right)),
            Self::Disjoint => Ok(left.disjoint(right)),
            Self::Contains => Ok(left.contains(right)),
            Self::Adjacent => Ok(left.adjacent(right)),
            Self::LessThan | Self::LessThanOrEqual | Self::GreaterThan | Self::GreaterThanOrEqual | Self::Between | Self::Implies => Err(Refusal::OperatorNotForType),
        }
    }

    fn point_judge<R: Ranged>(&self, span: &R, point: i64) -> Result<Outcome, Refusal> {
        match self {
            Self::Contains => Ok(span.contains_point(point)),
            Self::Equal
            | Self::NotEqual
            | Self::LessThan
            | Self::LessThanOrEqual
            | Self::GreaterThan
            | Self::GreaterThanOrEqual
            | Self::Between
            | Self::Overlaps
            | Self::Disjoint
            | Self::Adjacent
            | Self::Implies => Err(Refusal::OperatorNotForType),
        }
    }

    /// The operator applied to two values, by the left value's type.
    pub(super) fn judge(&self, left: &Value, right: &Value) -> Result<Outcome, Refusal> {
        match left.value_type() {
            ValueType::Fact(FactType::Time | FactType::Amount | FactType::Number) => self.ordered_judge(left.int()?, right.int()?),
            ValueType::Fact(FactType::Decimal) => self.ordered_judge(left.decimal_held()?, right.decimal_held()?),
            ValueType::Fact(FactType::YesNo) => self.logical_judge(*left.flag()?, *right.flag()?),
            ValueType::Fact(FactType::Text) => self.ordered_judge(left.text_held()?, right.text_held()?),
            ValueType::Fact(FactType::Bytes) => self.ordered_judge(left.bytes_held()?, right.bytes_held()?),
            ValueType::Id => self.ordered_judge(left.id_held()?, right.id_held()?),
            ValueType::TimeSpan => match right.value_type() {
                ValueType::Fact(FactType::Time) => self.point_judge(left.times()?, *right.int()?),
                ValueType::TimeSpan
                | ValueType::Fact(FactType::Amount | FactType::Number | FactType::Decimal | FactType::YesNo | FactType::Text | FactType::Bytes)
                | ValueType::Id
                | ValueType::AmountSpan => self.span_judge(left.times()?, right.times()?),
            },
            ValueType::AmountSpan => match right.value_type() {
                ValueType::Fact(FactType::Amount) => self.point_judge(left.amounts()?, *right.int()?),
                ValueType::AmountSpan
                | ValueType::Fact(FactType::Time | FactType::Number | FactType::Decimal | FactType::YesNo | FactType::Text | FactType::Bytes)
                | ValueType::Id
                | ValueType::TimeSpan => self.span_judge(left.amounts()?, right.amounts()?),
            },
        }
    }
}
