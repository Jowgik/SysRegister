//! The rules of a value type that a rule's operands are held to.

use super::operand::Operand;
use super::sides::Sides;
use crate::refusal::Refusal;
use crate::value::ValueType;
use base::fact::FactType;

/// The rules of a value type that a rule's operands are held to: written once, as the value type's own methods.
impl ValueType {
    /// Both operands are of this one type.
    pub(super) fn same(&self, right: &Self) -> Result<(), Refusal> {
        if self == right { Ok(()) } else { Err(Refusal::OperandTypesDiffer) }
    }

    /// The type has an order: a less-than, a greater-than and a between apply.
    pub(super) const fn ordered(&self) -> Result<(), Refusal> {
        match self {
            Self::Fact(FactType::Time | FactType::Amount | FactType::Number | FactType::Decimal | FactType::Text | FactType::Bytes) | Self::Id => Ok(()),
            Self::Fact(FactType::YesNo) | Self::TimeSpan | Self::AmountSpan => Err(Refusal::OperatorNotForType),
        }
    }

    /// The type of a point a span of this type holds.
    pub(super) const fn point(&self) -> Result<Self, Refusal> {
        match self {
            Self::TimeSpan => Ok(Self::Fact(FactType::Time)),
            Self::AmountSpan => Ok(Self::Fact(FactType::Amount)),
            Self::Fact(_) | Self::Id => Err(Refusal::OperatorNotForType),
        }
    }

    /// `right` is a plain operand, no bounds, of this type.
    pub(super) fn plain(&self, right: &Operand) -> Result<(), Refusal> {
        match right.sides() {
            Sides::Bounds(..) => Err(Refusal::BoundsMisplaced),
            Sides::One => self.same(&right.value_type()),
        }
    }
}
