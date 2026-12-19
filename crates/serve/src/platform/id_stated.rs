//! The reading of a fact's value as an id.

use base::fact::FactValue;
use base::id::{self, Uuid};
use contract::refusal::Refusal;

/// The id a fact states: the sixteen bytes of an id attribute (`state::declared_id`).
///
/// # Errors
/// `FactOutsideVersion` for a value that is not bytes; the abstract unit's refusal of bytes that are not an id's.
pub(super) fn id_stated(value: &FactValue) -> Result<Uuid, Refusal> {
    let bytes = <[u8; 16]>::try_from(value.bytes_or(Refusal::FactOutsideVersion)?).map_err(|_wrong_length| Refusal::FactOutsideVersion)?;
    Ok(id::from_bytes(bytes)?)
}
