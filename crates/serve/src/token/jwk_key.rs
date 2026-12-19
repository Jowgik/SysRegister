//! A JWK read into the issuer key it is.

use super::der;
use super::issuer_key::IssuerKey;
use super::jwk::Jwk;
use super::public::Public;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use contract::refusal::Refusal;

/// The bytes of a JWK member a key of its type must hold.
fn member(value: Option<&String>) -> Result<Vec<u8>, Refusal> {
    URL_SAFE_NO_PAD.decode(value.ok_or(Refusal::IssuerKeysUnread)?).map_err(|_not_base64url| Refusal::IssuerKeysUnread)
}

/// A coordinate of a P-256 point: 32 bytes.
fn coordinate(value: Option<&String>) -> Result<[u8; 32], Refusal> {
    <[u8; 32]>::try_from(member(value)?).map_err(|_not_thirty_two| Refusal::IssuerKeysUnread)
}

impl Jwk {
    /// The issuer key the JWK is.
    ///
    /// # Errors
    /// `IssuerKeysUnread` for an RSA, P-256 or Ed25519 key missing a member its type holds, or one whose member is not base64url.
    pub(super) fn key(self) -> Result<IssuerKey, Refusal> {
        let public = match (self.kty.as_str(), self.crv.as_deref()) {
            ("RSA", _no_curve) => Public::Rsa(der::rsa_public(&member(self.n.as_ref())?, &member(self.e.as_ref())?)?),
            ("EC", Some("P-256")) => {
                let mut point = vec![4_u8];
                point.extend_from_slice(&coordinate(self.x.as_ref())?);
                point.extend_from_slice(&coordinate(self.y.as_ref())?);
                Public::P256(point)
            }
            ("OKP", Some("Ed25519")) => Public::Ed25519(coordinate(self.x.as_ref())?),
            (_type, _curve) => Public::Other,
        };
        Ok(IssuerKey { kid: self.kid, public })
    }
}
