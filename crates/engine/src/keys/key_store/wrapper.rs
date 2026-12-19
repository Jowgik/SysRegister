//! Gives a wall's wrapping key over the service's memory.

use crate::keys::key_store::KeyStore;
use crate::keys::wrap_key::WrapKey;
use crate::refusal::Refusal;
use base::id::Uuid;

impl KeyStore {
    /// The wrapping key of `wall` over the service's map of value keys, without loading them: for an open that reads one row.
    pub(super) async fn wrapper(&self, wall: Uuid) -> Result<WrapKey, Refusal> {
        Ok(WrapKey::derived_with(wall, *self.secret(wall).await?, self.values.clone()))
    }
}
