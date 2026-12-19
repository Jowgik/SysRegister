//! A signed request of an act by names, not yet proven.

use super::act_bodies::NamedActBody;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::wire::{self, Asked};
use trigger::claim::Received;

/// A signed request to turn an act body written with names into the body the engine reads, not yet proven.
#[derive(Debug)]
pub struct NamedAct {
    pub(super) project: Uuid,
    pub(super) text: String,
    pub(super) received: Received,
}

impl NamedAct {
    /// The claim and its proof, which the front counts once (`Front::entered`) before it proves them.
    #[must_use]
    pub const fn received(&self) -> &Received {
        &self.received
    }

    /// The request of `POST /v1/walls/{wall}/acts/named`: the proof signs the wall and the body's exact text.
    ///
    /// # Errors
    /// `BodyNotJson`, `NotBase64`; the abstract unit's refusal of an id; a proof's refusals.
    pub fn parse(body: &[u8], wall: Uuid) -> Result<Self, Refusal> {
        let parsed: NamedActBody = wire::json(body)?;
        let received = parsed.proof.received(wall, Asked::Written.named(wall, &parsed.body)?)?;
        Ok(Self { project: id::parse(&parsed.project)?, text: parsed.body, received })
    }
}
