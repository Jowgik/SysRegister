//! The signature of the platform wall's operator.

use super::wall::Platform;
use base::id;
use contract::refusal::Refusal;
use trigger::claim::Signer;
use trigger::key::OriginKey;

impl Platform {
    pub(super) fn origin_key(&self) -> Result<OriginKey, Refusal> {
        let key = self.place.key();
        Ok(OriginKey::new(|named| key.named(named), self.secret.as_slice())?)
    }

    /// The operator's signer of one act, its claim issued now.
    pub(super) fn signer(&self) -> Result<Signer, Refusal> {
        self.place.signer(self.origin_key()?, id::issue())
    }
}
