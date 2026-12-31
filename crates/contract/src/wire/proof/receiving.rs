//! Reads the claim a proof signs.

use crate::place::{KeyIds, Place};
use crate::refusal::Refusal;
use crate::wire::encoding::bytes;
use crate::wire::proof::ProofBody;
use base::id::{self, Uuid};
use trigger::claim::{Custom, OperationKey, Received};

impl ProofBody {
    /// The claim this proof signs over `hash`, naming `wall`, not yet proven.
    ///
    /// # Errors
    /// The refusal of an id that `id::parse` does not read; `NotBase64` when the signature is not base64; the refusal of
    /// `Received::restored`.
    pub fn received(&self, wall: Uuid, hash: [u8; 32]) -> Result<Received, Refusal> {
        let (claim, origin, key) = (id::parse(&self.id)?, id::parse(&self.origin)?, id::parse(&self.key)?);
        let place = Place::new(wall, KeyIds::new(origin, key, id::parse(&self.agent)?), id::parse(&self.action)?);
        Ok(Received::restored(origin, |name| place.named(claim, &name), hash, Custom::stored(self.custom.as_deref()), key, &bytes(&self.signature)?)?)
    }

    /// The typed engine operation identity this proof carries, or none when it names no operation key. The identity is the
    /// origin and the `custom` key text, independent of the trigger id `id` and of any framework call id.
    ///
    /// # Errors
    /// The refusal of an origin id that `id::parse` does not read; the custom key's one check (`CustomKeyLength`,
    /// `CustomKeyBlank`, `TextHoldsNul`).
    pub fn operation_key(&self) -> Result<Option<OperationKey>, Refusal> {
        let origin = id::parse(&self.origin)?;
        let custom = Custom::stored(self.custom.as_deref());
        Ok(OperationKey::of(origin, &custom)?)
    }
}
