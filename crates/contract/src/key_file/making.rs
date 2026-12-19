//! Makes a new key.

use crate::key_file::held_key::KeyFile;
use crate::key_file::refusal::Refusal;
use crate::secret;
use base::id::Uuid;
use std::collections::BTreeMap;
use trigger::key::OriginKey;
use zeroize::Zeroizing;

impl KeyFile {
    /// A new pair from the front's one maker of secret bytes (`secret::drawn`), made with `origin` and `id`, placed on no wall yet.
    ///
    /// # Errors
    /// The front's refusal when the random bytes cannot be read; the trigger unit's refusal of the secret.
    pub fn made(origin: Uuid, id: Uuid) -> Result<Self, Refusal> {
        let secret = secret::drawn().map_err(Refusal::Refused)?;
        let public = OriginKey::public_of(secret.as_slice()).map_err(Refusal::refused)?;
        Ok(Self { secret: Zeroizing::new(secret.as_slice().to_vec()), public: public.to_vec(), origin, id, walls: BTreeMap::new() })
    }
}
