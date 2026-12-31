//! The reading of a deploy from its body.

use super::asked::Deploy;
use super::body::DeployBody;
use super::ends::Signs;
use super::target::Target;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::wire;
use engine::kind_rules::updates::UpdateReason;
use engine::refusal::Refusal as EngineRefusal;

impl Deploy {
    /// The deploy of `POST /v1/walls/{wall}/deploy`, the project being `project`.
    ///
    /// # Errors
    /// `NotBase64`, `TargetUnknown`; the abstract unit's refusal of an id; the engine's refusal of a command's bytes; a proof's refusals;
    /// the one rule of a reason (`transaction::stated_reason`).
    pub fn of(body: DeployBody, project: Uuid) -> Result<Self, Refusal> {
        let target = Target::of(&body.environment)?;
        let wall = id::parse(&body.wall)?;
        let mut acts = Vec::with_capacity(body.acts.len());
        for act in &body.acts {
            acts.push((id::parse(&act.wall)?, wire::command(&act.command)?));
        }
        Ok(Self {
            project: body.project_proof.received(project, Self::asked(project, &target)?)?,
            walled: body.wall_proof.received(wall, Self::asked(wall, &target)?)?,
            definitions: body.definitions,
            target,
            wall,
            acts,
            signs: Signs::of(body.ends_kinds),
            // A caller written before the reason was asked states none: its deploy is served, and its acts record that none was stated.
            reason: match &body.reason {
                Some(stated) => UpdateReason::stated(stated).map_err(|refused| Refusal::Malformed(EngineRefusal::from(refused)))?,
                None => UpdateReason::Unstated,
            },
        })
    }
}
