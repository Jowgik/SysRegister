//! Which operands an operator applies to.

use super::operand::Operand;
use super::operator::Operator;
use super::sides::Sides;
use crate::refusal::Refusal;
use crate::value::ValueType;
use base::fact::FactType;

impl Operator {
    /// Whether the operator applies to `left` and `right`: their types, their bounds and their order.
    pub(super) fn admits(&self, left: &Operand, right: &Operand) -> Result<(), Refusal> {
        let kind = left.value_type();
        if let Sides::Bounds(..) = left.sides() {
            return Err(Refusal::BoundsMisplaced);
        }
        match self {
            Self::Between => match right.sides() {
                Sides::Bounds(low, high) => {
                    kind.same(&low.value_type())?;
                    kind.same(&high.value_type())?;
                    kind.ordered()?;
                    low.ascends_to(high)
                }
                Sides::One => Err(Refusal::BoundsMisplaced),
            },
            Self::Equal | Self::NotEqual => kind.plain(right),
            Self::Implies => {
                kind.plain(right)?;
                match kind {
                    ValueType::Fact(FactType::YesNo) => Ok(()),
                    ValueType::Fact(FactType::Time | FactType::Amount | FactType::Number | FactType::Decimal | FactType::Text | FactType::Bytes) | ValueType::Id | ValueType::TimeSpan | ValueType::AmountSpan => {
                        Err(Refusal::OperatorNotForType)
                    }
                }
            }
            Self::LessThan | Self::LessThanOrEqual | Self::GreaterThan | Self::GreaterThanOrEqual => {
                kind.plain(right)?;
                kind.ordered()
            }
            Self::Overlaps | Self::Disjoint | Self::Adjacent => {
                kind.plain(right)?;
                match kind.point() {
                    Ok(_point) => Ok(()),
                    Err(refusal) => Err(refusal),
                }
            }
            Self::Contains => {
                let point = kind.point()?;
                match (right.sides(), right.value_type() == kind || right.value_type() == point) {
                    (Sides::One, true) => Ok(()),
                    (Sides::One, false) => Err(Refusal::OperandTypesDiffer),
                    (Sides::Bounds(..), true | false) => Err(Refusal::BoundsMisplaced),
                }
            }
        }
    }
}
