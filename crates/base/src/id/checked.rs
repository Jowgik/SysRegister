//! The check that a value read is an id of version 7.

use crate::refusal::Refusal;
use uuid::{Uuid, Variant};

/// RFC 9562 version 7: the 48-bit time field first, so ids issued in one process sort by creation (section 5.7).
const VERSION: usize = 7;

/// Outside text naming an id: refused unless it is a uuid of version 7.
///
/// # Errors
/// `IdMalformed` when the text is no uuid; `IdNotVersion7` for any other version or variant.
pub fn parse(text: &str) -> Result<Uuid, Refusal> {
    let read = Uuid::try_parse(text).map_err(|_not_a_uuid| Refusal::IdMalformed)?;
    checked(read)
}

/// Sixteen stored bytes naming an id: refused unless they are a uuid of version 7.
///
/// # Errors
/// `IdNotVersion7` for any other version or variant.
pub fn from_bytes(bytes: [u8; 16]) -> Result<Uuid, Refusal> {
    checked(Uuid::from_bytes(bytes))
}

pub(super) fn checked(read: Uuid) -> Result<Uuid, Refusal> {
    if read.get_version_num() == VERSION && read.get_variant() == Variant::RFC4122 {
        Ok(read)
    } else {
        Err(Refusal::IdNotVersion7)
    }
}
