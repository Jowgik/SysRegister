//! The reading of an ID token from its text.

use super::algorithm::Algorithm;
use super::claims::Claims;
use super::header::Header;
use super::id_token::IdToken;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use contract::refusal::Refusal;

/// The bytes a base64url part holds.
fn part(text: &str) -> Result<Vec<u8>, Refusal> {
    URL_SAFE_NO_PAD.decode(text).map_err(|_not_base64url| Refusal::TokenMalformed)
}

impl IdToken {
    /// The ID token `text` is: three base64url parts, a header naming an asymmetric algorithm, and an ID token's claims.
    ///
    /// # Errors
    /// `TokenMalformed`; `TokenAlgorithmRefused`.
    pub fn read(text: &str) -> Result<Self, Refusal> {
        let mut parts = text.split('.');
        let (Some(header), Some(claims), Some(signature), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
            return Err(Refusal::TokenMalformed);
        };
        let read: Header = serde_json::from_slice(&part(header)?).map_err(|_not_a_header| Refusal::TokenMalformed)?;
        let algorithm = Algorithm::of(read.alg)?;
        let claims_read: Claims = serde_json::from_slice(&part(claims)?).map_err(|_not_claims| Refusal::TokenMalformed)?;
        let mut signed = Vec::new();
        signed.extend_from_slice(header.as_bytes());
        signed.push(b'.');
        signed.extend_from_slice(claims.as_bytes());
        Ok(Self { text: String::from(text), algorithm, kid: read.kid, claims: claims_read, signed, signature: part(signature)? })
    }
}
