//! A stored value as what it compares as.

use super::scalar::Scalar;
use base::fact::{FactType, FactValue};

/// The scalar a stored value compares as, none for a value of a type a filter cannot name.
pub(super) fn scalar_of(value: &FactValue) -> Option<Scalar> {
    // A value's content is read by its own accessors (`text_or`, `number_or`, `time_or`) and, for an amount and a flag, by its one encoding
    // (`encode`: an amount's 8 big-endian, a flag's 1).
    match value.fact_type() {
        FactType::Time => match value.time_or(()) {
            Ok(whole) => Some(Scalar::Whole(whole)),
            Err(()) => None,
        },
        FactType::Number => match value.number_or(()) {
            Ok(whole) => Some(Scalar::Whole(whole)),
            Err(()) => None,
        },
        FactType::Text => match value.text_or(()) {
            Ok(text) => Some(Scalar::Words(String::from(text))),
            Err(()) => None,
        },
        FactType::Amount => match <[u8; 8]>::try_from(value.encode().as_slice()) {
            Ok(bytes) => Some(Scalar::Whole(i64::from_be_bytes(bytes))),
            Err(_wrong_length) => None,
        },
        FactType::YesNo => match value.encode().as_slice() {
            [flag] => Some(Scalar::Flag(*flag == 1)),
            [] | [_, _, ..] => None,
        },
        FactType::Bytes | FactType::Decimal => None,
    }
}
