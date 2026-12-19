//! The one check of a fact against its declaration.

use super::checked::CheckedFact;
use super::declaration::FactDeclaration;
use super::limits::Limits;
use super::text_limits::TextLimits;
use crate::declaration::refusal::{FactRefusal as Refusal, Refusal as DeclarationRefusal};
use base::fact::FactValue;

impl FactDeclaration {
    /// The one check of a fact: `value` is of the declared type and within its limits.
    ///
    /// # Errors
    /// `ValueTypeMismatch` for a value of another type; `FactBelowRange` or `FactAboveRange` for a time, amount or number
    /// out of its range; `FactNotAllowed` for a yes/no or a text outside its allowed values; `FactOutsideFormat` for a text
    /// with a character its format does not admit; `FactTooShort` or `FactTooLong` for a text or bytes out of its length;
    /// the record unit's refusal of a text or bytes over 1 MiB.
    pub fn check(&self, value: &FactValue) -> Result<CheckedFact, Refusal> {
        let checked = match value {
            FactValue::Time { 0: time, .. } => {
                let Limits::Time(span) = &self.limits else { return Err(DeclarationRefusal::ValueTypeMismatch.into()) };
                span.place(*time, Refusal::FactBelowRange, Refusal::FactAboveRange)?;
                value.clone()
            }
            FactValue::Amount { 0: amount, .. } => {
                let Limits::Amount(span) = &self.limits else { return Err(DeclarationRefusal::ValueTypeMismatch.into()) };
                span.place(*amount, Refusal::FactBelowRange, Refusal::FactAboveRange)?;
                value.clone()
            }
            FactValue::YesNo { 0: flag, .. } => {
                let Limits::YesNo(allowed) = &self.limits else { return Err(DeclarationRefusal::ValueTypeMismatch.into()) };
                if !allowed.admits(*flag) {
                    return Err(Refusal::FactNotAllowed);
                }
                value.clone()
            }
            FactValue::Text { 0: text, .. } => {
                let Limits::Text(limits) = &self.limits else { return Err(DeclarationRefusal::ValueTypeMismatch.into()) };
                TextLimits::fits(&limits.format, limits.length.clone(), text)?;
                limits.choices.check(text)?;
                value.clone()
            }
            FactValue::Bytes { 0: bytes, .. } => {
                let Limits::Bytes(span) = &self.limits else { return Err(DeclarationRefusal::ValueTypeMismatch.into()) };
                let length = i64::try_from(bytes.len()).map_err(|_too_long| Refusal::FactTooLong)?;
                span.place(length, Refusal::FactTooShort, Refusal::FactTooLong)?;
                value.clone()
            }
            FactValue::Number { 0: number, .. } => {
                let Limits::Number(span) = &self.limits else { return Err(DeclarationRefusal::ValueTypeMismatch.into()) };
                span.place(*number, Refusal::FactBelowRange, Refusal::FactAboveRange)?;
                value.clone()
            }
            FactValue::Decimal { 0: decimal, .. } => {
                let Limits::Decimal(limits) = &self.limits else { return Err(DeclarationRefusal::ValueTypeMismatch.into()) };
                if decimal.scale() != limits.scale {
                    return Err(Refusal::FactScaleWrong);
                }
                limits.units.place(decimal.units(), Refusal::FactBelowRange, Refusal::FactAboveRange)?;
                value.clone()
            }
        };
        Ok(CheckedFact { attribute: self.attribute, value: checked })
    }
}
