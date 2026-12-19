//! The finding of the key a token names.

use super::issuer_key::IssuerKey;
use contract::refusal::Refusal;

/// The key of `keys` a token names by `kid`; a token that names none is checked under the set's one key, and only when it holds one.
///
/// # Errors
/// `IssuerKeyUnknown`.
pub(super) fn named<'a>(keys: &'a [IssuerKey], kid: Option<&str>) -> Result<&'a IssuerKey, Refusal> {
    match (kid, keys) {
        (None, [one]) => Ok(one),
        (None, _none_or_several) => Err(Refusal::IssuerKeyUnknown),
        (Some(kid), held) => {
            for key in held {
                if key.kid.as_deref() == Some(kid) {
                    return Ok(key);
                }
            }
            Err(Refusal::IssuerKeyUnknown)
        }
    }
}
