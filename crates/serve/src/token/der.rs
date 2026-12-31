//! The DER the verification algorithms read: an RSA public key from a JWK's `n` and `e`, and an ECDSA signature from a JWS's `r` and
//! `s`.

use contract::refusal::Refusal;

/// A DER length.
fn length(count: usize) -> Result<Vec<u8>, Refusal> {
    match u8::try_from(count) {
        Ok(short) if short < 0x80 => Ok(vec![short]),
        Ok(short) => Ok(vec![0x81, short]),
        Err(_past_one_byte) => {
            let [high, low] = u16::try_from(count).map_err(|_too_long| Refusal::IssuerKeysUnread)?.to_be_bytes();
            Ok(vec![0x82, high, low])
        }
    }
}

/// A DER element of `tag` holding `content`.
fn element(tag: u8, content: &[u8]) -> Result<Vec<u8>, Refusal> {
    let mut element = vec![tag];
    element.extend(length(content.len())?);
    element.extend_from_slice(content);
    Ok(element)
}

/// A DER INTEGER of the unsigned big-endian `bytes`: its leading zeros dropped, and one zero put first when its high bit is set.
fn integer(bytes: &[u8]) -> Result<Vec<u8>, Refusal> {
    let trimmed: Vec<u8> = bytes.iter().copied().skip_while(|byte| *byte == 0).collect();
    let mut content = Vec::new();
    match trimmed.first() {
        None => content.push(0),
        Some(first) if *first >= 0x80 => {
            content.push(0);
            content.extend_from_slice(&trimmed);
        }
        Some(_below) => content.extend_from_slice(&trimmed),
    }
    element(0x02, &content)
}

/// The PKCS#1 `RSAPublicKey` of the modulus `n` and the exponent `e`.
pub(super) fn rsa_public(n: &[u8], e: &[u8]) -> Result<Vec<u8>, Refusal> {
    let mut both = integer(n)?;
    both.extend(integer(e)?);
    element(0x30, &both)
}

/// The DER `ECDSA-Sig-Value` of a JWS's ES256 signature, `r` and `s` of 32 bytes each.
pub(super) fn ecdsa_signature(raw: &[u8]) -> Result<Vec<u8>, Refusal> {
    let (r, s) = raw.split_at_checked(32).ok_or(Refusal::TokenSignatureFails)?;
    if s.len() != 32 {
        return Err(Refusal::TokenSignatureFails);
    }
    let mut both = integer(r)?;
    both.extend(integer(s)?);
    element(0x30, &both).map_err(|_too_long| Refusal::TokenSignatureFails)
}
