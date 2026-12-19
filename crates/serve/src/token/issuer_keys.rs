//! The reading of an issuer's key set.

use super::issuer_key::IssuerKey;
use super::jwk::Jwk;
use contract::refusal::Refusal;
use serde::Deserialize;

/// The keys of an issuer's key set, as its `jwks_uri` answered it: the bytes of a JWK set, its `keys`.
///
/// # Errors
/// `IssuerKeysUnread`.
pub fn issuer_keys(bytes: &[u8]) -> Result<Vec<IssuerKey>, Refusal> {
    let set: serde_json::Value = serde_json::from_slice(bytes).map_err(|_not_json| Refusal::IssuerKeysUnread)?;
    let listed = Vec::<Jwk>::deserialize(set.get("keys").ok_or(Refusal::IssuerKeysUnread)?).map_err(|_not_a_set| Refusal::IssuerKeysUnread)?;
    let mut keys = Vec::new();
    for jwk in listed {
        keys.push(jwk.key()?);
    }
    Ok(keys)
}
