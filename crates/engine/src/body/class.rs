//! A class of characters on the wire.

use crate::declaration::fact::Class;
use serde::Deserialize;

/// A class of characters a text admits.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassBody {
    Digit,
    Letter,
    Space,
    Punctuation,
    LineBreak,
    Tab,
    Symbol,
    Mark,
    UnicodePunctuation,
}

impl ClassBody {
    /// The declaration unit's class.
    pub(super) const fn class(&self) -> Class {
        match self {
            Self::Digit => Class::Digit,
            Self::Letter => Class::Letter,
            Self::Space => Class::Space,
            Self::Punctuation => Class::Punctuation,
            Self::LineBreak => Class::LineBreak,
            Self::Tab => Class::Tab,
            Self::Symbol => Class::Symbol,
            Self::Mark => Class::Mark,
            Self::UnicodePunctuation => Class::UnicodePunctuation,
        }
    }
}
