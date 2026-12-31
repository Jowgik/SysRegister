//! The envelope of a stored command whose personal values are sealed: its original signed hash, then the command's own bytes.

use crate::command::Stored;
use crate::refusal::Refusal;
use base::codec::{Put, Take};
use crate::recorded::fault::Fault;

/// The first number of a command stored with sealed personal values: no origination case uses it, so a command without sealed
/// values keeps its exact bytes and old stored commands read as they always did.
pub(super) const CASE: i64 = 4;

/// Wrap `inner`, the stored bytes of `command` with its personal values sealed, under its original signed `hash`.
#[must_use]
pub(super) fn wrap(hash: [u8; 32], inner: &[u8]) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    bytes.number(CASE);
    bytes.bytes(&hash);
    bytes.extend_from_slice(inner);
    bytes
}

/// The stored envelope `bytes` holds, when it is one: the original signed hash and the exact bytes, with the inner command's
/// slice.
///
/// # Errors
/// The codec's refusal when the number is cut short; when the hash is no 32 bytes, `WidthWrong` of the store's bytes and `SentWidthWrong`
/// of a caller's, `T` being their source.
pub(super) fn unwrap<'a, T: Take<'a>>(bytes: &'a [u8]) -> Result<Option<(Stored, &'a [u8])>, Refusal> {
    let mut take = T::over(bytes);
    if take.number()? != CASE {
        return Ok(None);
    }
    let hash: [u8; 32] = take.bytes()?.try_into().map_err(|_width| Refusal::Recorded(T::named(Fault::WidthWrong, Fault::SentWidthWrong)))?;
    Ok(Some((Stored::new(hash, bytes.to_vec()), take.rest()?)))
}
