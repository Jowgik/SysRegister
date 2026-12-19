//! The limits of a declared fact on the wire.

use crate::body::class::ClassBody;
use crate::declaration::fact::{Class, StatedLimits};
use serde::Deserialize;
use std::collections::BTreeSet;

/// The values a text may take: any its format and length admit, or only these.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChoicesBody {
    Any,
    Only(Vec<String>),
}

/// The limits a fact type declares, by the type's name: each takes the parts its type takes and no other.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum LimitsBody {
    Time { earliest: i64, latest: i64 },
    Amount { least: i64, most: i64 },
    YesNo { low: i64, high: i64 },
    Text { shortest: i64, longest: i64, format: Vec<ClassBody>, choices: ChoicesBody },
    Bytes { shortest: i64, longest: i64 },
    Number { least: i64, most: i64 },
    Decimal { scale: i64, least: i64, most: i64 },
}

impl LimitsBody {
    /// The limits as the declaration unit states them.
    pub(super) fn stated(&self) -> StatedLimits {
        match self {
            Self::Time { earliest, latest } => StatedLimits::time(*earliest, *latest),
            Self::Amount { least, most } => StatedLimits::amount(*least, *most),
            Self::YesNo { low, high } => StatedLimits::yes_no(*low, *high),
            Self::Text { shortest, longest, format, choices } => {
                let classes: BTreeSet<Class> = format.iter().map(|each| each.class()).collect();
                match choices {
                    ChoicesBody::Any => StatedLimits::text(*shortest, *longest, classes),
                    ChoicesBody::Only(allowed) => StatedLimits::text_of(*shortest, *longest, classes, &allowed.iter().map(String::as_str).collect::<Vec<_>>()),
                }
            }
            Self::Bytes { shortest, longest } => StatedLimits::bytes(*shortest, *longest),
            Self::Number { least, most } => StatedLimits::number(*least, *most),
            Self::Decimal { scale, least, most } => StatedLimits::decimal(*scale, *least, *most),
        }
    }
}
