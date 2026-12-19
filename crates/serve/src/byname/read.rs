//! A signed read of a unit by fact names, not yet proven.

use super::unit_bodies::NamedReadBody;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::wire::{self, Asked};
use trigger::claim::Received;

/// A signed read of a unit by fact names, not yet proven.
#[derive(Debug)]
pub struct NamedRead {
    pub(super) project: Uuid,
    pub(super) unit: Uuid,
    pub(super) names: Vec<String>,
    pub(super) received: Received,
}

impl NamedRead {
    /// The claim and its proof, which the front counts once (`Front::entered`) before it proves them.
    #[must_use]
    pub const fn received(&self) -> &Received {
        &self.received
    }

    /// The read of `POST /v1/walls/{wall}/units/{unit}/named`: the proof signs the wall, the unit and the names, in the order asked.
    ///
    /// # Errors
    /// As `NamedAct::parse`.
    pub fn parse(body: &[u8], wall: Uuid, unit: &str) -> Result<Self, Refusal> {
        let parsed: NamedReadBody = wire::json(body)?;
        let unit = id::parse(unit)?;
        let received = parsed.proof.received(wall, Asked::Looked.listing(unit, &parsed.names)?)?;
        Ok(Self { project: id::parse(&parsed.project)?, unit, names: parsed.names, received })
    }
}
