//! Seals a personal value under its own data key.

use crate::keys::identity::ValueId;
use crate::keys::wrap_key::WrapKey;
use crate::refusal::Refusal;

/// The byte a sealed personal value begins with: a value that begins otherwise is no sealed value, so a plaintext can never be
/// read as one (design.md section 10).
pub(super) const SEALED: u8 = 0x01;

impl WrapKey {
    /// The value `value`'s plaintext `plain`, sealed under its own data key: `SEALED`, then the ciphertext with its tag. No key
    /// material sits beside the value; the data key is the key service's own row (design.md section 10).
    ///
    /// # Errors
    /// `ValueKeyUnusable` when ring refuses a key; `ValueSealFailed` when it refuses the plaintext; `WallKeyUnavailable` when no
    /// data key can be drawn.
    pub fn seal(&self, value: &ValueId, plain: &[u8]) -> Result<Vec<u8>, Refusal> {
        self.seal_copy(value, 0, plain)
    }

    /// The `copy`th copy of the value `value`'s plaintext `plain` one stored command holds, sealed under the value's own data key,
    /// the one key every copy of it shares (`seal` is the first copy): `SEALED`, then the ciphertext with its tag. The key module alone
    /// reads the bare bytes: `Sealed` is what it gives of them.
    ///
    /// # Errors
    /// As `seal`.
    pub(in crate::keys) fn seal_copy(&self, value: &ValueId, copy: u64, plain: &[u8]) -> Result<Vec<u8>, Refusal> {
        let data = self.data_key(value)?;
        let value_nonce = self.copy_nonce(value, copy);
        let mut sealed = plain.to_vec();
        Self::seal_bytes(&data, value_nonce, &mut sealed)?;
        let capacity = 1_usize.checked_add(sealed.len()).ok_or(Refusal::ValueSealFailed)?;
        let mut out = Vec::with_capacity(capacity);
        out.push(SEALED);
        out.extend_from_slice(&sealed);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::in_memory::MemoryKeys;
    use crate::keys::sealed::Sealed;
    use crate::keys::service::KeyService;
    use base::fact::FactValue;
    use support::failure::{Failure, same};

    /// A personal value seals under its own key and opens only with its own identity: another value's key never opens it, and its
    /// plaintext is never in the sealed bytes (design.md section 10).
    #[test]
    fn a_personal_value_seals_under_its_own_key_and_opens_only_with_it() -> Result<(), Failure> {
        let wall = base::id::issue();
        let key = WrapKey::derived(wall, [7_u8; 32]);
        let value = ValueId::fact(wall, base::id::issue(), base::id::issue(), base::id::issue());
        let plain = FactValue::text("secret name")?;
        let sealed = Sealed::of(&key, &value, &plain)?;
        same("the sealed bytes hold the plaintext", &sealed.bytes().windows("secret name".len()).any(|window| window == b"secret name"), &false)?;
        let opened = key.open(&value, sealed.bytes())?;
        same("the value opened", opened.as_slice(), plain.encode().as_slice())?;
        let other = ValueId::fact(wall, base::id::issue(), base::id::issue(), base::id::issue());
        same("another value's key opens this value", &key.open(&other, sealed.bytes()).is_ok(), &false)
    }

    /// Whether the memory service holds a data key for `value`: its row in the service's own database.
    fn kept(keys: &MemoryKeys, value: &ValueId) -> Result<bool, Failure> {
        Ok(keys.values.lock()?.keys.contains_key(value))
    }

    /// The design's key store: one random data key per value, drawn at the first seal and kept wrapped in the service's own
    /// database. Sealing the same value twice gives the same bytes, erasure deletes the key's row, and a value whose key was
    /// never drawn has no open path (design.md section 10).
    #[test]
    fn the_same_value_seals_to_the_same_bytes_and_erasure_deletes_its_key() -> Result<(), Failure> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        runtime.block_on(async {
            let keys = MemoryKeys::new();
            let wall = base::id::issue();
            let _key = keys.found(wall).await?;
            let value = ValueId::fact(wall, base::id::issue(), base::id::issue(), base::id::issue());
            let first = keys.wrap_key(wall).await?.seal(&value, b"secret name")?;
            let second = keys.wrap_key(wall).await?.seal(&value, b"secret name")?;
            same("the bytes the same value seals to again", &second, &first)?;
            same("the sealed bytes hold the plaintext", &first.windows(b"secret name".len()).any(|window| window == b"secret name"), &false)?;
            let _opened = keys.open_value(wall, value.clone(), first.clone()).await?;
            same("the value's key row is kept", &kept(&keys, &value)?, &true)?;
            keys.erase(wall, value.clone()).await?;
            same("the value's key row stays after its erasure", &kept(&keys, &value)?, &false)?;
            same("an erased value opens", &keys.open_value(wall, value, first).await.is_ok(), &false)?;
            let never = ValueId::fact(wall, base::id::issue(), base::id::issue(), base::id::issue());
            let mut blob = vec![SEALED];
            blob.extend_from_slice(&[0_u8; 16]);
            match keys.open_value(wall, never, blob).await {
                Err(Refusal::ValueErased) => Ok(()),
                other => Err(Failure::unrefused(&Refusal::ValueErased, &other)),
            }
        })
    }
}
