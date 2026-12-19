//! Whether a value lies between two bounds.

use crate::compare::Ordered;
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::value::{Value, ValueType};
use base::fact::FactType;

impl Value {
    /// Whether this value lies between `low` and `high`, both ends included, by its type.
    pub(super) fn between_judge(&self, low: &Self, high: &Self) -> Result<Outcome, Refusal> {
        match self.value_type() {
            ValueType::Fact(FactType::Time | FactType::Amount | FactType::Number) => Ok(self.int()?.between(low.int()?, high.int()?)),
            ValueType::Fact(FactType::Text) => Ok(self.text_held()?.between(low.text_held()?, high.text_held()?)),
            ValueType::Fact(FactType::Bytes) => Ok(self.bytes_held()?.between(low.bytes_held()?, high.bytes_held()?)),
            ValueType::Id => Ok(self.id_held()?.between(low.id_held()?, high.id_held()?)),
            ValueType::Fact(FactType::Decimal) => Ok(self.decimal_held()?.between(low.decimal_held()?, high.decimal_held()?)),
            ValueType::Fact(FactType::YesNo) | ValueType::TimeSpan | ValueType::AmountSpan => Err(Refusal::OperatorNotForType),
        }
    }

    /// This value, as a low bound, is at or below `high`.
    pub(super) fn ascends_to(&self, high: &Self) -> Result<(), Refusal> {
        match self.between_judge(self, high)? {
            Outcome::Holds => Ok(()),
            Outcome::Refused(refusal) => Err(refusal),
        }
    }
}
