//! Gives the trigger unit each half of a key.

use crate::key_file::held_key::KeyFile;
use crate::key_file::refusal::Refusal;
use crate::place::Place;
use trigger::key::{OriginKey, PublicKey};

impl KeyFile {
    /// The private key that signs on `place`.
    ///
    /// # Errors
    /// The trigger unit's refusal of the secret.
    pub fn signing(&self, place: &Place) -> Result<OriginKey, Refusal> {
        let ids = place.key();
        OriginKey::new(|named| ids.named(named), &self.secret).map_err(Refusal::refused)
    }

    /// The public half, named by `place`'s ids.
    ///
    /// # Errors
    /// The trigger unit's refusal of the public half.
    pub fn public(&self, place: &Place) -> Result<PublicKey, Refusal> {
        let ids = place.key();
        PublicKey::parse(|named| ids.named(named), &self.public).map_err(Refusal::refused)
    }
}
