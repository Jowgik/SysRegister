//! The deploy route.

use super::answer::{AppliedAnswer, DeployAnswer, KindEndsAnswer, RefusedAnswer};
use super::asked::Deploy;
use super::planned::Planned;
use super::target_version::TargetVersion;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::definitions::Definitions;
use contract::names::Names;
use contract::refusal::{Answered, Refusal, Repeat};
use contract::wire::{self, Environment};
use engine::outcome::Outcome;
use serde_json::json;
use std::collections::BTreeMap;

impl Front {
    /// `POST /v1/walls/{wall}/deploy`: the acts the call carries applied in order, each proven by the wall's keys as every act is, until one
    /// is refused; then what is left to sign.
    pub(crate) async fn deploy(&self, project: Uuid, deploy: Deploy) -> Result<Reply, Refusal> {
        let (opened_project, opened_wall) = (self.opened(project).await?, self.opened(deploy.wall).await?);
        if opened_project.environment != Environment::Live || opened_wall.environment != deploy.target.environment() {
            return Err(Refusal::WallOfAnotherEnvironment);
        }
        let _project_deployer = self.proven(&opened_project, &deploy.project, &Deploy::CALLS).await?;
        let _wall_deployer = self.proven(&opened_wall, &deploy.walled, &Deploy::CALLS).await?;
        // Compile and declare every Operation kind before any trigger: a trigger's call pins to the version the deploy declares or
        // holds, so the versions are read from just the operations, and handed to the compile that makes the trigger's body.
        let parsed = Definitions::parse(&deploy.definitions)?;
        let names = Names::of(project);
        let (carried, in_wall) = (self.carriages(&opened_project).await?, self.carriages(&opened_wall).await?.in_force(deploy.wall)?);
        let mut pinned = BTreeMap::new();
        for operation in parsed.operations(&names, &deploy.definitions)? {
            let _first = pinned.insert(String::from(operation.name()), TargetVersion::of(&carried, &in_wall, &operation)?.version());
        }
        let compiled = parsed.compile_with(&names, &deploy.definitions, &pinned)?;
        let mut applied = Vec::new();
        let mut refused = None;
        let mut answered = Answered::Whole;
        for (wall, command) in deploy.acts {
            if wall != project && wall != deploy.wall {
                return Err(Refusal::DeployWallForeign);
            }
            match self.apply(wall, wire::Act::of_command(command)).await? {
                Outcome::Applied(done) => applied.push(AppliedAnswer { wall: wall.to_string(), transaction: done.transaction().to_string(), first: done.is_first() }),
                Outcome::Refused(done) => {
                    answered = Answered::Refused(Refusal::Refused(done.cause()).class());
                    refused = Some(RefusedAnswer::of(wall, &done.cause(), done.transaction(), done.named(), done.is_first(), None));
                    break;
                }
                // The same refusal again is the deploy's answer as the first was: the acts applied before it, its units and what is
                // left to sign. Its transaction is the first refusal's, the one that records it.
                Outcome::Repeated(done) => {
                    answered = Answered::Refused(Refusal::Repeated(Repeat::new(done.cause(), done.first())).class());
                    refused = Some(RefusedAnswer::of(wall, &done.cause(), done.first(), done.named(), false, Some(done.history())));
                    break;
                }
                Outcome::Unproven(refusal) => return Err(Refusal::Trigger(refusal)),
            }
        }
        let Planned { next, sealing, ends } = self.planned(&opened_project, &opened_wall, &compiled, &deploy.definitions, &deploy.signs, &deploy.reason).await?;
        let done = refused.is_none() && next.is_empty() && sealing.is_empty();
        let answer = DeployAnswer { project: project.to_string(), wall: deploy.wall.to_string(), environment: String::from(deploy.target.word()), applied, refused, sealing, next, kind_ends: KindEndsAnswer::of(ends), done };
        Ok(Reply { answered, body: json!(answer) })
    }
}
