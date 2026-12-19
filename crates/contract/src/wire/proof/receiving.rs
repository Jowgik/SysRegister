//! Reads the claim a proof signs.

use crate::place::{KeyIds, Place};
use crate::refusal::Refusal;
use crate::wire::encoding::bytes;
use crate::wire::proof::ProofBody;
use base::id::{self, Uuid};
use trigger::claim::{Custom, Received};

impl ProofBody {
    /// The claim this proof signs over `hash`, naming `wall`, not yet proven.
    pub fn received(&self, wall: Uuid, hash: [u8; 32]) -> Result<Received, Refusal> {
        let (claim, origin, key) = (id::parse(&self.id)?, id::parse(&self.origin)?, id::parse(&self.key)?);
        let place = Place::new(wall, KeyIds::new(origin, key, id::parse(&self.agent)?), id::parse(&self.action)?);
        Ok(Received::restored(origin, |name| place.named(claim, name), hash, Custom::stored(self.custom.as_deref()), key, &bytes(&self.signature)?)?)
    }
}
