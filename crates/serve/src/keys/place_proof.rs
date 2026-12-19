//! The proving of a place read.

use super::place_ask::PlaceAsk;
use crate::{Front, admitted, now_micros};
use base::fact::Facts;
use base::id::{self, Uuid};
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use contract::wire::Asked;
use trigger::claim::Received;
use trigger::key::{KeyEndRow, KeyNamed, KeyRow, KeySet, PublicKey};

impl Front {
    /// The place read proven, the project wall it was proven on, the wall whose environment sets the limit of the key's requests, and the
    /// agent its claim names. It is the proof `place` holds the answer to, made before the read is counted (`caller::Caller`).
    ///
    /// # Errors
    /// `KeyUnknown` for a key no product states; the refusals of `place_proven`.
    pub(crate) async fn place_proved(&self, ask: &PlaceAsk) -> Result<(Uuid, Uuid), Refusal> {
        let (product, _target) = self.key_of(ask.key).await?;
        let keys = self.product_keys(product).await?;
        let project = self.wall_keys(&self.opened(keys.project).await?).await?;
        let received = ask.proof.received(keys.project, Asked::Place.hash(ask.key)?)?;
        Self::place_proven(&project, ask.key, &received)?;
        Ok((keys.project, received.claim().agent()))
    }

    /// The place read proven: the claim names the key's wall within the window, the key is current on that wall's rows `held`, and its
    /// signature holds under the key's bytes. The claim's agent is not held to the key's, because the client does not know it: the key
    /// is proven here as the claim's own agent.
    pub(super) fn place_proven(held: &KeySet, key: Uuid, received: &Received) -> Result<(), Refusal> {
        let wall = held.wall();
        admitted(received.claim(), wall)?;
        let at = now_micros()?;
        let own = held.named(key)?;
        own.valid_at(at)?;
        let claimed = received.claim().agent();
        let public = PublicKey::parse(
            |named| match named {
                KeyNamed::Origin => own.origin(),
                KeyNamed::Id => own.id(),
                KeyNamed::Agent => claimed,
            },
            &own.bytes(),
        )?;
        let none: [KeyEndRow<Marked>; 0] = [];
        let only = KeySet::of(wall, &[KeyRow::stored(wall, id::issue(), public, own.validity().start())?], &none)?;
        let _proven = received.clone().verify(&only, at, Facts::None)?;
        Ok(())
    }
}
