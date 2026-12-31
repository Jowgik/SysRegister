//! Decodes percent-encoded text.

use crate::refusal::Refusal;

/// The text a percent-encoded query value holds: each `%` and its two hexadecimal digits are the byte they name.
///
/// # Errors
/// `KindUnnamed` when a `%` has no two hexadecimal digits after it, or the bytes are not UTF-8.
pub fn unescaped(text: &str) -> Result<String, Refusal> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.bytes();
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let digits = [rest.next().ok_or(Refusal::KindUnnamed)?, rest.next().ok_or(Refusal::KindUnnamed)?];
            if !digits.iter().all(u8::is_ascii_hexdigit) {
                return Err(Refusal::KindUnnamed);
            }
            let pair = std::str::from_utf8(&digits).map_err(|_not_text| Refusal::KindUnnamed)?;
            bytes.push(u8::from_str_radix(pair, 16).map_err(|_not_hex| Refusal::KindUnnamed)?);
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).map_err(|_not_utf8| Refusal::KindUnnamed)
}
