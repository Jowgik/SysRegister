//! Carries a value's identity as the bytes the key service's row holds.

use crate::keys::identity::ValueId;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;

impl ValueId {
    /// The value as the key service's row names it: wall, transaction, holder, attribute, slot, each fixed width.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(72);
        bytes.extend_from_slice(self.wall.as_bytes());
        bytes.extend_from_slice(self.tx.as_bytes());
        bytes.extend_from_slice(self.holder.as_bytes());
        bytes.extend_from_slice(self.attribute.as_bytes());
        bytes.extend_from_slice(&self.slot.to_be_bytes());
        bytes
    }

    /// The value `encode` gives back, for a row the key service reads.
    ///
    /// # Errors
    /// `StoredNotSixteenBytes` for an id that is not 16 bytes; `ValueSealFailed` for bytes of another length.
    pub fn decode(bytes: &[u8]) -> Result<Self, Refusal> {
        if bytes.len() != 72 {
            return Err(Refusal::ValueSealFailed);
        }
        let id = |at: usize| -> Result<Uuid, Refusal> {
            let end = at.checked_add(16).ok_or(Refusal::ValueSealFailed)?;
            let slice = bytes.get(at..end).ok_or(Refusal::ValueSealFailed)?;
            Ok(Uuid::from_slice(slice).map_err(|_not_16| UnitRefusal::StoredNotSixteenBytes)?)
        };
        let slot = u64::from_be_bytes(bytes.get(64..72).ok_or(Refusal::ValueSealFailed)?.try_into().map_err(|_not_8| Refusal::ValueSealFailed)?);
        Ok(Self { wall: id(0)?, tx: id(16)?, holder: id(32)?, attribute: id(48)?, slot })
    }
}
