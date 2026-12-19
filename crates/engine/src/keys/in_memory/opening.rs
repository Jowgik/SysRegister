//! Opens a sealed value with the key the map holds.

use crate::keys::identity::ValueId;
use crate::keys::in_memory::MemoryKeys;
use crate::refusal::Refusal;
use base::id::Uuid;
use zeroize::Zeroizing;

#[cfg(feature = "memory-keys")]
impl MemoryKeys {
    /// The plaintext of `value`, or `ValueErased` when the service holds no key for it and `ValueSealFailed` when the blob is no
    /// sealed value of it.
    pub(super) fn opened(&self, wall: Uuid, value: ValueId, blob: Vec<u8>) -> Result<Zeroizing<Vec<u8>>, Refusal> {
        self.wrapping(wall)?.open(&value, blob.as_slice())
    }
}
