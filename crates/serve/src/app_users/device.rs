//! The beginning of a user's device key.

use super::usher::Usher;
use crate::token::SignedIn;
use crate::{Front, Opened};
use base::id::{self, Uuid};
use base::mark::Read as Marked;
use contract::place::KeyIds;
use contract::refusal::Refusal;
use engine::cause::Cause;
use engine::read::Read;
use node::refusal::Refusal as NodeRefusal;
use store::stored::Cell;
use store::trigger::key::KeyColumn;
use trigger::key::{KeyEnd, KeyRow, PublicKey};

impl Front {
    /// The device key of the sign-in `signed` standing on the wall `opened` for `agent`, begun by `usher` when the wall holds no
    /// key of those bytes, with the ID token stated in the same act when the token key keeps it: its ids. A device that signs in again
    /// with the key it has is answered with the key that stands, and no token is stated again.
    ///
    /// # Errors
    /// `DeviceKeyUsed` for a key another agent began or one that was ended; `DeviceGrantNotHeld` when the engine refuses the key because
    /// the user holds a grant the usher's agent does not hold itself (ADR 0009: "An agent may grant only what it holds"); the trigger
    /// unit's refusal of bytes that are no key; every other refusal of the act.
    pub(super) async fn device_begun(&self, opened: &Opened, usher: &Usher, agent: Uuid, signed: &SignedIn) -> Result<KeyIds, Refusal> {
        let device = signed.device();
        let _one = self.device_keys.lock().await;
        let asked = Read::<KeyRow<Marked>>::of()?.equals(KeyColumn::Public, Cell::Bytes(device.to_vec()));
        let rows: Vec<KeyRow<Marked>> = self.walls(&opened.environment).select(&opened.writer, &asked).await?;
        if rows.is_empty() {
            let ids = KeyIds::new(id::issue(), id::issue(), agent);
            let key = PublicKey::parse(|named| ids.named(named), device)?;
            return match Refusal::applied(&opened.writer.apply(usher.begins(key, signed)?).await?) {
                Ok(_transaction) => Ok(ids),
                // The writer judged every grant the user holds against the usher's own, in its turn (`Created::within`): the one judge,
                // so the front reads no grant beside it.
                Err(Refusal::Refused(Cause::Node(NodeRefusal::GrantGivenNotHeld))) => Err(Refusal::DeviceGrantNotHeld),
                Err(refused) => Err(refused),
            };
        }
        let held = self.wall_keys(opened).await?;
        for key in rows.iter().map(KeyRow::public) {
            match held.named(key.id())?.validity().end() {
                KeyEnd::Open if key.agent() == agent => return Ok(KeyIds::new(key.origin(), key.id(), key.agent())),
                KeyEnd::Open | KeyEnd::Ended(_) => {}
            }
        }
        Err(Refusal::DeviceKeyUsed)
    }
}
