//! The beginning of a user's device key.

use super::usher::Usher;
use crate::{Front, Opened};
use base::id::{self, Uuid};
use base::mark::Read as Marked;
use contract::place::KeyIds;
use contract::refusal::Refusal;
use engine::read::Read;
use store::stored::Cell;
use store::trigger::key::KeyColumn;
use trigger::key::{KeyEnd, KeyRow, PublicKey};

impl Front {
    /// The key `device` of the agent `user` standing on the wall `opened`, begun by `usher` when the wall holds no key of those bytes: its
    /// ids. A device that signs in again with the key it has is answered with the key that stands.
    ///
    /// # Errors
    /// `DeviceKeyUsed` for a key another agent began or one that was ended; the trigger unit's refusal of bytes that are no key; the
    /// refusal of the act: the engine refuses a key for an agent that holds a grant the usher's agent does not hold itself (ADR 0009).
    pub(super) async fn device_begun(&self, opened: &Opened, usher: &Usher, user: Uuid, device: &[u8; 32]) -> Result<KeyIds, Refusal> {
        let asked = Read::<KeyRow<Marked>>::of()?.equals(KeyColumn::Public, Cell::Bytes(device.to_vec()));
        let rows: Vec<KeyRow<Marked>> = self.walls(&opened.environment).select(&opened.writer, &asked).await?;
        if rows.is_empty() {
            let ids = KeyIds::new(id::issue(), id::issue(), user);
            let key = PublicKey::parse(|named| ids.named(named), device)?;
            let _begun = Refusal::applied(&opened.writer.apply(usher.begins(key)?).await?)?;
            return Ok(ids);
        }
        let held = self.wall_keys(opened).await?;
        for key in rows.iter().map(KeyRow::public) {
            match held.named(key.id())?.validity().end() {
                KeyEnd::Open if key.agent() == user => return Ok(KeyIds::new(key.origin(), key.id(), key.agent())),
                KeyEnd::Open | KeyEnd::Ended(_) => {}
            }
        }
        Err(Refusal::DeviceKeyUsed)
    }
}
