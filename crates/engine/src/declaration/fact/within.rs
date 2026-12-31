//! Whether a value is within the limit that bounds it.

use super::allowed::Allowed;
use super::choices::Choices;
use super::class::Class;
use super::span::Span;
use super::text_limits::TextLimits;
use crate::declaration::format::admits_text;
use crate::declaration::refusal::FactRefusal as Refusal;
use std::collections::BTreeSet;

impl Span {
    /// Whether `value` is within the span: `below` when it is under the least, `above` when it is over the most.
    pub(super) fn place(&self, value: i64, below: Refusal, above: Refusal) -> Result<(), Refusal> {
        if value < self.least {
            Err(below)
        } else if value > self.most {
            Err(above)
        } else {
            Ok(())
        }
    }
}

impl Allowed {
    /// Whether `flag` is allowed.
    pub(super) const fn admits(&self, flag: bool) -> bool {
        match self {
            Self::No => !flag,
            Self::Yes => flag,
            Self::Either => true,
        }
    }
}

impl Choices {
    /// Whether `text` is a value the choices allow.
    ///
    /// # Errors
    /// `FactNotAllowed` for a text the stated values do not hold.
    pub(super) fn check(&self, text: &str) -> Result<(), Refusal> {
        match self {
            Self::Any => Ok(()),
            Self::Only(allowed) => {
                if allowed.contains(text) { Ok(()) } else { Err(Refusal::FactNotAllowed) }
            }
        }
    }
}

impl TextLimits {
    /// Whether `text` is of the format and the length: the refusals of a fact.
    pub(super) fn fits(format: &BTreeSet<Class>, length: &Span, text: &str) -> Result<(), Refusal> {
        if !admits_text(format, text) {
            return Err(Refusal::FactOutsideFormat);
        }
        let count = i64::try_from(text.chars().count()).map_err(|_too_long| Refusal::FactTooLong)?;
        length.place(count, Refusal::FactTooShort, Refusal::FactTooLong)
    }
}
