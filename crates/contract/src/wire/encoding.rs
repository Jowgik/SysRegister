//! Carries bytes as base64 text.

use crate::refusal::Refusal;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

/// Bytes from their base64 text.
///
/// # Errors
/// `NotBase64`.
pub fn bytes(text: &str) -> Result<Vec<u8>, Refusal> {
    STANDARD.decode(text).map_err(|_not_base64| Refusal::NotBase64)
}

/// Bytes as the wire holds them.
#[must_use]
pub fn base64(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}
