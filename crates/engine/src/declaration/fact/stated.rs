//! The limits of a fact type as stated, before they are checked.

use super::class::Class;
use crate::declaration::refusal::FactRefusal as Refusal;
use base::fact::FactType;
use base::fact::Need;
use std::collections::BTreeSet;

/// A declaration as stated from outside, or as read from its row: the limits its fact type takes, each checked by
/// `FactDeclaration::parse`; this is no declaration. It is one case per fact type (`Stated`), built only by the calls below,
/// so a statement holds exactly the parts its type takes: a format and the allowed values only for a text, a scale only for
/// a decimal, and a low and a high limit for every type (founder, Decided 2026-11-13c: "what declaration. type them").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatedLimits {
    pub(super) stated: Stated,
    pub(super) required: Need,
}

/// The stated parts of one fact type's limits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stated {
    Time { earliest: i64, latest: i64 },
    Amount { least: i64, most: i64 },
    YesNo { low: i64, high: i64 },
    Text { shortest: i64, longest: i64, format: BTreeSet<Class>, choices: StatedChoices },
    Bytes { shortest: i64, longest: i64 },
    Number { least: i64, most: i64 },
    Decimal { scale: i64, least: i64, most: i64 },
}

/// The values a stated text may take, before they are checked (`Choices`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatedChoices {
    /// Any value the format and the length admit.
    Any,
    /// Only these values, each checked by `TextLimits::choices_of`.
    Only(Vec<String>),
}

impl StatedLimits {
    const fn stated(stated: Stated) -> Self {
        Self { stated, required: Need::Optional }
    }

    /// The earliest and the latest time, in micros.
    #[must_use]
    pub const fn time(earliest: i64, latest: i64) -> Self {
        Self::stated(Stated::Time { earliest, latest })
    }

    /// The least and the most amount, in minor units.
    #[must_use]
    pub const fn amount(least: i64, most: i64) -> Self {
        Self::stated(Stated::Amount { least, most })
    }

    /// The values a yes/no allows, as a span over no (0) and yes (1).
    #[must_use]
    pub const fn yes_no(low: i64, high: i64) -> Self {
        Self::stated(Stated::YesNo { low, high })
    }

    /// The shortest and the longest length of bytes.
    #[must_use]
    pub const fn bytes(shortest: i64, longest: i64) -> Self {
        Self::stated(Stated::Bytes { shortest, longest })
    }

    /// The least and the most number.
    #[must_use]
    pub const fn number(least: i64, most: i64) -> Self {
        Self::stated(Stated::Number { least, most })
    }

    /// A text of any value its shortest and longest length, in characters, and its format admit.
    #[must_use]
    pub const fn text(shortest: i64, longest: i64, format: BTreeSet<Class>) -> Self {
        Self::stated(Stated::Text { shortest, longest, format, choices: StatedChoices::Any })
    }

    /// A text of only the values `allowed`, each of its length and format and stated once.
    #[must_use]
    pub fn text_of(shortest: i64, longest: i64, format: BTreeSet<Class>, allowed: &[&str]) -> Self {
        let choices = StatedChoices::Only(allowed.iter().map(|choice| (*choice).to_owned()).collect());
        Self::stated(Stated::Text { shortest, longest, format, choices })
    }

    /// A decimal: the digits after the point every value holds, 0 to 18, and the least and the most whole units at that scale
    /// (1.50 at scale 2 is 150 units).
    #[must_use]
    pub const fn decimal(scale: i64, least: i64, most: i64) -> Self {
        Self::stated(Stated::Decimal { scale, least, most })
    }

    /// The limits of a fact type that takes a low and a high limit and nothing else, the type read from its number by
    /// the reader of a row or of stored bytes.
    ///
    /// # Errors
    /// `LimitsMissing` for a text or a decimal, which take a format or a scale too.
    pub const fn spanned(fact_type: &FactType, low: i64, high: i64) -> Result<Self, Refusal> {
        match fact_type {
            FactType::Time => Ok(Self::time(low, high)),
            FactType::Amount => Ok(Self::amount(low, high)),
            FactType::YesNo => Ok(Self::yes_no(low, high)),
            FactType::Bytes => Ok(Self::bytes(low, high)),
            FactType::Number => Ok(Self::number(low, high)),
            FactType::Text | FactType::Decimal => Err(Refusal::LimitsMissing),
        }
    }

    /// Whether a start must state the fact (`Need::Required`: a start that states no fact of the attribute is refused, JG314).
    #[must_use]
    pub const fn needing(mut self, need: Need) -> Self {
        self.required = need;
        self
    }
}
