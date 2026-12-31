//! The order of a new key.

use super::key_bodies::NewKeyBody;
use crate::deploy::Target;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::wire::FactorBody;
use trigger::key::KeyMeta;
use trigger::refusal::Refusal as TriggerRefusal;

/// The order of a new key, parsed.
#[derive(Debug)]
pub struct NewKey {
    pub(super) developer: Uuid,
    pub(super) target: Target,
    pub(super) second_factor: Option<FactorBody>,
    pub(super) meta: KeyMeta,
}

impl NewKey {
    /// The order a body holds.
    ///
    /// # Errors
    /// The abstract unit's refusal of the id; `TargetUnknown` for an environment that is neither.
    pub fn of(body: NewKeyBody) -> Result<Self, Refusal> {
        let developer = id::parse(&body.developer)?;
        let name = body.name.as_deref().ok_or(TriggerRefusal::KeyNameMissing)?;
        let reason = body.reason.as_deref().ok_or(TriggerRefusal::KeyReasonMissing)?;
        let tag = body.tag.as_deref().ok_or(TriggerRefusal::KeyTagMissing)?;
        let role = body.role.as_deref().ok_or(TriggerRefusal::KeyRoleMissing)?;
        let meta = KeyMeta::new(developer, name, reason, tag, role)?;
        Ok(Self { developer, target: Target::of(&body.environment)?, second_factor: body.second_factor, meta })
    }
}
