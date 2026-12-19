//! The making of the portal's public key, as the platform wall names it.

use super::wall::Platform;
use contract::refusal::Refusal;
use trigger::key::PublicKey;

impl Platform {
    /// The portal's public key `bytes`, named as the platform wall registers it: the operator's origin and agent under the portal's
    /// key id. The one place the portal's key is made, for the platform wall's registration and for the portal's reads (`grant`).
    pub(crate) fn portal_key(&self, bytes: &[u8]) -> Result<PublicKey, Refusal> {
        let ids = self.place.key().with_id(self.portal);
        Ok(PublicKey::parse(|named| ids.named(named), bytes)?)
    }
}
