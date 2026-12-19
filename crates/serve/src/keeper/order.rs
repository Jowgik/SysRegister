//! The order of a new key.

use super::key_bodies::NewKeyBody;
use crate::deploy::Target;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::wire::{self, FactorBody};

/// The order of a new key, parsed.
#[derive(Debug)]
pub struct NewKey {
    pub(super) developer: Uuid,
    pub(super) target: Target,
    pub(super) second_factor: Option<FactorBody>,
}

impl NewKey {
    /// The order a body holds.
    ///
    /// # Errors
    /// `BodyNotJson`; the abstract unit's refusal of the id; `TargetUnknown` for an environment that is neither.
    pub fn parse(body: &[u8]) -> Result<Self, Refusal> {
        let parsed: NewKeyBody = wire::json(body)?;
        Ok(Self { developer: id::parse(&parsed.developer)?, target: Target::of(&parsed.environment)?, second_factor: parsed.second_factor })
    }
}
