//! A stored value as what it compares as.

use super::scalar::Scalar;
use base::fact::{FactType, FactValue};
use base::refusal::Refusal;

/// The scalar a stored value compares as.
///
/// # Errors
/// `StoredKindMismatch` for bytes and a decimal, which no order takes (`Sort::of`), and for a value whose content is not of its type.
pub(super) fn scalar_of(value: &FactValue) -> Result<Scalar, Refusal> {
    // A value's content is read by its own accessors (`text_or`, `number_or`, `time_or`) and, for an amount and a flag, by its one encoding
    // (`encode`: an amount's 8 big-endian, a flag's 1).
    match value.fact_type() {
        FactType::Time => value.time_or(Refusal::StoredKindMismatch).map(Scalar::Whole),
        FactType::Number => value.number_or(Refusal::StoredKindMismatch).map(Scalar::Whole),
        FactType::Text => value.text_or(Refusal::StoredKindMismatch).map(|text| Scalar::Words(String::from(text))),
        FactType::Amount => <[u8; 8]>::try_from(value.encode().as_slice())
            .map(|bytes| Scalar::Whole(i64::from_be_bytes(bytes)))
            .map_err(|_wrong_length| Refusal::StoredKindMismatch),
        FactType::YesNo => match value.encode().as_slice() {
            [flag] => Ok(Scalar::Flag(*flag == 1)),
            [] | [_, _, ..] => Err(Refusal::StoredKindMismatch),
        },
        FactType::Bytes | FactType::Decimal => Err(Refusal::StoredKindMismatch),
    }
}
