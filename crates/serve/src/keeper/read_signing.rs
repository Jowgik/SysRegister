//! The platform administration agent's signing of a read (ADR 0017; founder, 2026-12-21: "then C").

use super::administrator::Administrator;
use super::seat::Seat;
use contract::place::Place;
use contract::refusal::Refusal;
use trigger::claim::{Claim, Received};
use trigger::key::OriginKey;

impl Administrator {
    /// The read `asked`, which the portal signed for a superuser on the platform wall, signed again by this agent with its key at
    /// `seat`: on the wall the seat is on, under the same claim id (so the same time and window), action, hash and custom key, naming
    /// this agent. The wall's own key rows prove it, and the agent's read grant there limits it; nothing of the key is kept past it.
    ///
    /// # Errors
    /// The trigger unit's refusals of the seed and of the claim.
    pub(crate) fn signs_read(&self, seat: &Seat, asked: &Claim) -> Result<Received, Refusal> {
        let key = OriginKey::new(|named| seat.ids.named(named), self.seed.as_slice())?;
        let place = Place::new(seat.wall, seat.ids.clone(), asked.action());
        Ok(Claim::new(&key, |name| place.named(asked.id(), &name), asked.payload(), asked.custom().clone())?.sign(&key)?)
    }
}
