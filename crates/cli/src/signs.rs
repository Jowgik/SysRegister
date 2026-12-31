//! What signs for a developer or an operator: a key file, or a secret key the front made (`sreg_secret_`). Each gives the private key as
//! it signs on a place; the claim and the signer made of it are written once, here.

use crate::args::Claimed;
use contract::key_file::{self, KeyFile};
use contract::place::Place;
use contract::refusal::Refusal;
use serve::keys::Secret;
use trigger::claim::{Claim, Custom, Received, Signer};
use trigger::key::{KeyNamed, OriginKey};

/// A holder of a private key, which never shows it.
pub(crate) trait Signs {
    /// The private key as it signs on `place`.
    ///
    /// # Errors
    /// The trigger unit's refusal of the secret.
    fn origin_key(&self, place: &Place) -> Result<OriginKey, Refusal>;

    /// The claim on `place` over `hash`, signed.
    ///
    /// # Errors
    /// The trigger unit's refusal of the secret or the claim.
    fn received(&self, place: &Place, claim: Claimed, hash: [u8; 32]) -> Result<Received, Refusal> {
        let signing = self.origin_key(place)?;
        let claim = claim.id();
        Ok(Claim::new(&signing, |name| place.named(claim, &name), hash, Custom::Absent)?.sign(&signing)?)
    }

    /// The signer of a command on `place` (`Place::signer`, the one custom-key form).
    ///
    /// # Errors
    /// The trigger unit's refusal of the secret or the custom key.
    fn signer(&self, place: &Place, claim: Claimed) -> Result<Signer, Refusal> {
        place.signer(self.origin_key(place)?, claim.id())
    }
}

impl Signs for KeyFile {
    /// The key file refuses a place's signing by the trigger unit's refusal alone, given with its own code: the file was read and its
    /// place found before a place is given here, so the other cases are of no step that signs.
    fn origin_key(&self, place: &Place) -> Result<OriginKey, Refusal> {
        self.signing(place).map_err(|refused| match refused {
            key_file::Refusal::Refused(refusal) => refusal,
            key_file::Refusal::Unread(_)
            | key_file::Refusal::NotAKeyFile(_)
            | key_file::Refusal::KeyNotBase64
            | key_file::Refusal::Unmade(_)
            | key_file::Refusal::Unwritten(_)
            | key_file::Refusal::WallUnknown
            | key_file::Refusal::NotOneWall => Refusal::StepUnknown,
        })
    }
}

impl Signs for Secret {
    fn origin_key(&self, place: &Place) -> Result<OriginKey, Refusal> {
        self.signing(place.key().named(&KeyNamed::Agent))
    }
}
