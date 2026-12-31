//! The limits as the bytes a stored command holds.

use super::choices::{Choices, ChoicesCase};
use super::limits::{Limits, Parts};
use super::stated::StatedLimits;
use crate::declaration::format::{bits, parse};
use base::codec::{Put, Take};
use base::fact::FactType;

impl Limits {
    /// The limits' bytes, as a stored command holds a declaration: the fact type, the low and the high limit as the store takes them
    /// (`Limits::span`), then a decimal's scale or a text's format and the case of its allowed values (`Choices::number`), each read
    /// by the fact type it follows; read back by `StatedLimits::take`.
    pub(crate) fn put(&self, put: &mut Vec<u8>) {
        put.number(self.fact_type().number());
        let (low, high) = self.span();
        put.number(low);
        put.number(high);
        match self.parts() {
            Parts::Spanned => {}
            Parts::Scaled(scale) => put.number(scale.digits()),
            Parts::Formatted(format, choices) => {
                put.number(bits(format));
                put.number(choices.number());
                match choices {
                    Choices::Any => {}
                    Choices::Only(allowed) => Choices::put_allowed(allowed, put),
                }
            }
        }
    }
}

impl StatedLimits {
    /// The limits `Limits::put` wrote, read back as the limits a declaration states, which `FactDeclaration::of` checks: the fact
    /// type, the span, then what is the fact type's own (a decimal's scale, a text's format and its choices) and nothing else.
    ///
    /// # Errors
    /// The codec's refusal of a malformed body; the source's refusal of a choices case no text has, `CaseUnknown` or `SentCaseUnknown`;
    /// the base refusal of a fact type number; `LimitsMissing` as `spanned` gives it.
    pub(crate) fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, crate::refusal::Refusal> {
        let fact_type = FactType::from_number(take.number()?)?;
        let (low, high) = (take.number()?, take.number()?);
        Ok(match fact_type {
            FactType::Decimal => Self::decimal(take.number()?, low, high),
            FactType::Text => {
                let format = parse(take.number()?)?;
                match ChoicesCase::taken::<T>(take.number()?)? {
                    ChoicesCase::Any => Self::text(low, high, format),
                    ChoicesCase::Only => Self::text_of(low, high, format, &Choices::take_allowed(take)?.iter().map(String::as_str).collect::<Vec<&str>>()),
                }
            }
            FactType::Time | FactType::Amount | FactType::YesNo | FactType::Bytes | FactType::Number => Self::spanned(&fact_type, low, high)?,
        })
    }
}
