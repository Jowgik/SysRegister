//! Makes the limits the declaration unit takes from the limits the file writes.

use crate::definitions::fact_file::FactFile;
use crate::definitions::limits_file::{ChoicesWord, ClassWord, LimitsFile};
use base::fact::Need;
use engine::declaration::fact::{Class, StatedLimits};
use std::collections::BTreeSet;

impl ClassWord {
    /// The declaration unit's class.
    pub(crate) const fn class(&self) -> Class {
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

impl LimitsFile {
    /// The limits as the declaration unit takes them, each type its own case.
    fn stated(&self) -> StatedLimits {
        match self {
            Self::Time { earliest, latest } => StatedLimits::time(*earliest, *latest),
            Self::Amount { least, most } => StatedLimits::amount(*least, *most),
            Self::YesNo { low, high } => StatedLimits::yes_no(*low, *high),
            Self::Text { shortest, longest, format, choices } => {
                let classes: BTreeSet<Class> = format.iter().map(ClassWord::class).collect();
                match choices {
                    ChoicesWord::Any => StatedLimits::text(*shortest, *longest, classes),
                    ChoicesWord::Only(allowed) => StatedLimits::text_of(*shortest, *longest, classes, &allowed.iter().map(String::as_str).collect::<Vec<_>>()),
                }
            }
            Self::Bytes { shortest, longest } => StatedLimits::bytes(*shortest, *longest),
            Self::Number { least, most } => StatedLimits::number(*least, *most),
            Self::Decimal { scale, least, most } => StatedLimits::decimal(*scale, *least, *most),
        }
    }
}

impl FactFile {
    /// The limits and the need together, as the declaration unit takes them.
    pub(super) fn stated(&self) -> StatedLimits {
        let need = if self.required { Need::Required } else { Need::Optional };
        self.limits.stated().needing(need)
    }
}
