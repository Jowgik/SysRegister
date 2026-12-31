//! A value of a filter on the wire.

use super::scalar::Scalar;
use contract::refusal::Refusal;
use base::fact::{FactType, FactValue};
use serde::{Deserialize, Serialize};

/// A value of a filter on the wire: its type's name and its content, the types a filter may name.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case", deny_unknown_fields)]
pub enum Typed {
    Time(i64),
    Amount(i64),
    Number(i64),
    YesNo(bool),
    Text(String),
}

impl Typed {
    pub(super) const fn fact_type(&self) -> FactType {
        match self {
            Self::Time(_) => FactType::Time,
            Self::Amount(_) => FactType::Amount,
            Self::Number(_) => FactType::Number,
            Self::YesNo(_) => FactType::YesNo,
            Self::Text(_) => FactType::Text,
        }
    }

    pub(super) fn scalar(&self) -> Scalar {
        match self {
            Self::Time(whole) | Self::Amount(whole) | Self::Number(whole) => Scalar::Whole(*whole),
            Self::YesNo(flag) => Scalar::Flag(*flag),
            Self::Text(text) => Scalar::Words(text.clone()),
        }
    }

    /// The text a contains condition looks for, through the one parser of a fact's text.
    ///
    /// # Errors
    /// `QueryValueWrong` for a value that is no text; the abstract unit's `TextTooLong` for a text longer than a fact holds.
    pub(super) fn part(&self) -> Result<FactValue, Refusal> {
        match self {
            Self::Text(text) => FactValue::text(text).map_err(Refusal::Unit),
            Self::Time(_) | Self::Amount(_) | Self::Number(_) | Self::YesNo(_) => Err(Refusal::QueryValueWrong),
        }
    }
}
