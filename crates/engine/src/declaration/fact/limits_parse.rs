//! Makes the limits of a declaration from the limits it states, each part checked.

use super::allowed::Allowed;
use super::choices::Choices;
use super::class::Class;
use super::decimal_limits::DecimalLimits;
use super::limits::Limits;
use super::span::Span;
use super::stated::{Stated, StatedChoices, StatedLimits};
use super::text_limits::TextLimits;
use crate::declaration::format::of;
use crate::declaration::refusal::FactRefusal as Refusal;
use base::blob;
use base::decimal::{Decimal, Scale};
use base::text;
use base::time;
use std::collections::BTreeSet;

impl TextLimits {
    /// The limits from their stated parts: the format holds a class (`format::of`, the one refusal of an empty format, so every
    /// path that states text limits meets it), and each allowed value is of the format and the length and is stated once.
    fn parse(least: i64, most: i64, format: &BTreeSet<Class>, choices: &StatedChoices) -> Result<Self, Refusal> {
        let format = of(format.clone())?;
        let length = Span::length(least, most, text::LIMIT)?;
        let choices = match choices {
            StatedChoices::Any => Choices::Any,
            StatedChoices::Only(stated) => Choices::Only(Self::choices_of(&format, length.clone(), stated)?),
        };
        Ok(Self { format, length, choices })
    }

    fn choices_of(format: &BTreeSet<Class>, length: Span, stated: &[String]) -> Result<BTreeSet<String>, Refusal> {
        if stated.is_empty() {
            return Err(Refusal::LimitsMissing);
        }
        let mut kept: BTreeSet<String> = BTreeSet::new();
        for choice in stated {
            Self::fits(format, length.clone(), choice).map_err(|_outside| Refusal::ChoiceOutsideLimits)?;
            if !kept.insert(text::parse(choice)?) {
                return Err(Refusal::ChoiceRepeated);
            }
        }
        Ok(kept)
    }
}

impl DecimalLimits {
    /// The limits from their stated parts: a scale of 0 to 18 and a least and a most that are units of a decimal.
    fn parse(least: i64, most: i64, digits: i64) -> Result<Self, Refusal> {
        let scale = Scale::from_number(digits).map_err(|_scale_too_large| Refusal::LimitOutOfType)?;
        let unit = |units: i64| Decimal::parse(units, digits).map(|held| held.units()).map_err(|_out_of_range| Refusal::LimitOutOfType);
        Ok(Self { scale, units: Span::of(unit(least)?, unit(most)?)? })
    }
}

impl Limits {
    pub(super) fn parse(stated: &StatedLimits) -> Result<Self, Refusal> {
        // A limit its type cannot hold is the declaration's own refusal, never a refusal of the abstract unit passed up: a time
        // before 1970 or the lowest amount states a limit out of its type (JG075), as a length below zero or a yes/no of two does.
        let time = |micros: i64| time::parse(micros).map_err(|_before_epoch| Refusal::LimitOutOfType);
        let amount = |minor: i64| base::amount::parse_minor(minor).map_err(|_the_lowest| Refusal::LimitOutOfType);
        match &stated.stated {
            Stated::Time { earliest, latest } => Ok(Self::Time(Span::of(time(*earliest)?, time(*latest)?)?)),
            Stated::Amount { least, most } => Ok(Self::Amount(Span::of(amount(*least)?, amount(*most)?)?)),
            Stated::YesNo { low, high } => Ok(Self::YesNo(Allowed::of(*low, *high)?)),
            Stated::Text { shortest, longest, format, choices } => Ok(Self::Text(TextLimits::parse(*shortest, *longest, format, choices)?)),
            Stated::Bytes { shortest, longest } => Ok(Self::Bytes(Span::length(*shortest, *longest, blob::LIMIT)?)),
            Stated::Number { least, most } => Ok(Self::Number(Span::of(*least, *most)?)),
            Stated::Decimal { scale, least, most } => Ok(Self::Decimal(DecimalLimits::parse(*least, *most, *scale)?)),
        }
    }
}
