//! The reading of a deploy from its body.

use super::asked::Deploy;
use super::body::DeployBody;
use super::target::Target;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::wire;

impl Deploy {
    /// The deploy of `POST /v1/walls/{wall}/deploy`, the project being `project`.
    ///
    /// # Errors
    /// `BodyNotJson`, `NotBase64`, `TargetUnknown`; the abstract unit's refusal of an id; the engine's refusal of a command's bytes; a
    /// proof's refusals.
    pub fn parse(body: &[u8], project: Uuid) -> Result<Self, Refusal> {
        let parsed: DeployBody = wire::json(body)?;
        let target = Target::of(&parsed.environment)?;
        let wall = id::parse(&parsed.wall)?;
        let mut acts = Vec::with_capacity(parsed.acts.len());
        for act in &parsed.acts {
            acts.push((id::parse(&act.wall)?, wire::command(&act.command)?));
        }
        Ok(Self {
            project: parsed.project_proof.received(project, Self::asked(project, target.clone())?)?,
            walled: parsed.wall_proof.received(wall, Self::asked(wall, target.clone())?)?,
            definitions: parsed.definitions,
            target,
            wall,
            acts,
        })
    }
}
