//! Is a stated value as the file writes it.

use crate::definitions::Fault;
use base::fact::FactValue;
use operators::value::Value;
use serde::Deserialize;

/// A stated value as the file writes it: its type and its value, each made by the one parser of its type.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ValueFile {
    /// A time, in microseconds.
    Time {
        /// The time.
        value: i64,
    },
    /// An amount, in minor units.
    Amount {
        /// The amount.
        value: i64,
    },
    /// A yes or no.
    YesNo {
        /// Yes or no.
        value: bool,
    },
    /// A text.
    Text {
        /// The text.
        value: String,
    },
    /// A whole number.
    Number {
        /// The number.
        value: i64,
    },
    /// A decimal, written as its digits with a point.
    Decimal {
        /// The decimal's text.
        value: String,
    },
}

impl ValueFile {
    /// The value, made by its type's own parser.
    ///
    /// # Errors
    /// `Unit` with the parser's refusal: a time before the epoch, an amount out of range, a text too long, a decimal malformed.
    pub fn value(&self) -> Result<Value, Fault> {
        let fact = match self {
            Self::Time { value } => FactValue::time(*value),
            Self::Amount { value } => FactValue::amount(*value),
            Self::YesNo { value } => Ok(FactValue::yes_no(*value)),
            Self::Text { value } => FactValue::text(value),
            Self::Number { value } => Ok(FactValue::number(*value)),
            Self::Decimal { value } => FactValue::decimal_text(value),
        }
        .map_err(Fault::Unit)?;
        Ok(Value::fact(fact))
    }
}
