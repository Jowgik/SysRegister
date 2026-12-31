//! The webhook key kind a product's walls hold (ADR 0014; founder, 2026-12-22: "ok.").

use base::id::Uuid;
use contract::refusal::Refusal;
use contract::state::{self, STATE, State};
use engine::declaration::fact::FactDeclaration;
use engine::seeds::{WEBHOOK_KEY_KIND, WEBHOOK_KEY_SEED};
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::{Shelf, Version};

/// The webhook key kind as the project wall `project` declares it, and as each wall of the project takes it (design.md 4.7): one unit for
/// each key, under the key's own id, active, its seed a sensitive fact the engine seals.
pub(crate) fn webhook_kind(project: Uuid) -> Result<Version<Entity>, Refusal> {
    let body = Entity::new(STATE, State::Active.text(), Sensitivity::NotSensitive, Access::Open)?.with(WEBHOOK_KEY_SEED, Sensitivity::Sensitive)?;
    Ok(Shelf::<Entity>::of(project).declared(WEBHOOK_KEY_KIND, body)?.1)
}

/// The declarations of the attributes a webhook key's unit states.
pub(crate) fn webhook_declarations() -> Result<Vec<FactDeclaration>, Refusal> {
    Ok(vec![state::declared(STATE)?, state::declared_secret(WEBHOOK_KEY_SEED)?])
}
