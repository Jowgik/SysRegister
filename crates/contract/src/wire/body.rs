//! Reads JSON bytes as a wire type.

use crate::refusal::Refusal;
use serde::Deserialize;

pub fn json<'a, T: Deserialize<'a>>(body: &'a [u8]) -> Result<T, Refusal> {
    serde_json::from_slice(body).map_err(|_not_json| Refusal::BodyNotJson)
}
