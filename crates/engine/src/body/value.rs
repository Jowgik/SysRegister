//! A fact's value on the wire.

use crate::refusal::Refusal as EngineRefusal;
use base::fact::FactValue;
use serde::Deserialize;

/// A fact's value on the wire: its type's name and its content, each type read by the one parser of its type.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum ValueBody {
    Time(i64),
    Amount(i64),
    YesNo(bool),
    Text(String),
    Bytes(Vec<u8>),
    Number(i64),
    Decimal(String),
}

impl ValueBody {
    /// The value, through the parser of its type.
    pub(super) fn value(&self) -> Result<FactValue, EngineRefusal> {
        Ok(match self {
            Self::Time(at) => FactValue::time(*at)?,
            Self::Amount(minor) => FactValue::amount(*minor)?,
            Self::YesNo(flag) => FactValue::yes_no(*flag),
            Self::Text(text) => FactValue::text(text)?,
            Self::Bytes(bytes) => FactValue::bytes(bytes)?,
            Self::Number(number) => FactValue::number(*number),
            Self::Decimal(text) => FactValue::decimal_text(text)?,
        })
    }
}
