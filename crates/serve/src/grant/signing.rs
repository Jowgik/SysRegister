//! Who signed a read: the portal for a superuser, or a key of the read wall.

use base::id::Uuid;
use contract::refusal::Refusal;
use trigger::claim::{Named, Received};

/// Who signed a read, by the key its proof names and the wall it reads (ADR 0017; founder, 2026-12-21: "then C").
#[derive(Debug)]
pub enum Signing {
    /// The portal's key, on a wall other than the platform's: a superuser's read, whose claim names the platform wall, where the
    /// portal's key row stands. It is proven there, then read as the read wall's platform administration agent.
    Portal(Box<Received>),
    /// Any other key: proven against the read wall's own key rows, as the agent its claim names.
    Wall,
}

impl Signing {
    /// Who signed `received` for a read of `wall`, the portal's key being `portal` and the platform wall `platform`. A portal read is
    /// taken as it came, its claim's wall the platform's (the console signs it there), the rest of the claim and its proof as they
    /// arrived.
    ///
    /// # Errors
    /// The trigger unit's refusals of the claim and the proof.
    pub(super) fn of(received: &Received, wall: Uuid, portal: Uuid, platform: Uuid) -> Result<Self, Refusal> {
        if received.proof().key() != portal || wall == platform {
            return Ok(Self::Wall);
        }
        let claim = received.claim();
        let named = |name: Named| match name {
            Named::Wall => platform,
            Named::Id => claim.id(),
            Named::Agent => claim.agent(),
            Named::Action => claim.action(),
        };
        let proof = received.proof();
        Ok(Self::Portal(Box::new(Received::restored(claim.origin(), named, claim.payload(), claim.custom().clone(), proof.key(), proof.signature())?)))
    }
}
