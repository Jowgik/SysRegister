//! Is the limits of a fact as the file writes them.

use base::fact::FactType;
use serde::Deserialize;

/// A class of characters a text admits, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassWord {
    /// The digits.
    Digit,
    /// Letters of any script.
    Letter,
    /// The space.
    Space,
    /// ASCII punctuation.
    Punctuation,
    /// The line break `\n`.
    LineBreak,
    /// The tab `\t`.
    Tab,
    /// Symbols of Unicode 15.1: currency, mathematical, modifier and other, emoji among them.
    Symbol,
    /// Combining marks of Unicode 15.1, anywhere in the text.
    Mark,
    /// Punctuation of any script, Unicode 15.1.
    UnicodePunctuation,
}

/// The values a text may take, as the file writes it: `"any"`, or `{"only": ["a", "b"]}`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChoicesWord {
    /// Any value the format and length admit.
    Any,
    /// Only these values.
    Only(Vec<String>),
}

/// The limits of a fact by its type, as the file writes them: each type takes the parts it takes and no other.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum LimitsFile {
    /// A time, in microseconds.
    Time { earliest: i64, latest: i64 },
    /// An amount, in minor units.
    Amount { least: i64, most: i64 },
    /// A yes or no, as a span over no (0) and yes (1).
    YesNo { low: i64, high: i64 },
    /// A text.
    Text { shortest: i64, longest: i64, format: Vec<ClassWord>, choices: ChoicesWord },
    /// Bytes.
    Bytes { shortest: i64, longest: i64 },
    /// A whole number.
    Number { least: i64, most: i64 },
    /// A decimal of a scale.
    Decimal { scale: i64, least: i64, most: i64 },
}

impl LimitsFile {
    /// The type of the fact the limits are of, each limits case its own type.
    pub(super) const fn fact_type(&self) -> FactType {
        match self {
            Self::Time { .. } => FactType::Time,
            Self::Amount { .. } => FactType::Amount,
            Self::YesNo { .. } => FactType::YesNo,
            Self::Text { .. } => FactType::Text,
            Self::Bytes { .. } => FactType::Bytes,
            Self::Number { .. } => FactType::Number,
            Self::Decimal { .. } => FactType::Decimal,
        }
    }

    /// Whether the fact is a text, the one type a state is stated in.
    pub(super) const fn is_text(&self) -> bool {
        match self {
            Self::Text { .. } => true,
            Self::Time { .. } | Self::Amount { .. } | Self::YesNo { .. } | Self::Bytes { .. } | Self::Number { .. } | Self::Decimal { .. } => false,
        }
    }
}
