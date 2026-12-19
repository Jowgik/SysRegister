//! The deploy route.

use super::answer::{AppliedAnswer, DeployAnswer, RefusedAnswer};
use super::asked::Deploy;
use super::target_version::target_version;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::definitions::Definitions;
use contract::names::Names;
use contract::refusal::{Refusal, Repeat};
use contract::wire::{self, Environment};
use engine::outcome::Outcome;
use hyper::StatusCode;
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
        let _project_reader = self.proven(&opened_project, &deploy.project).await?;
        let _wall_reader = self.proven(&opened_wall, &deploy.walled).await?;
        // Compile and declare every Operation kind before any trigger: a trigger's call pins to the version the deploy declares or
        // holds, so the versions are read from just the operations, and handed to the compile that makes the trigger's body.
        let parsed = Definitions::parse(&deploy.definitions)?;
        let names = Names::of(project);
        let in_force = self.carriages(&opened_project).await?.in_force(project)?;
        let mut pinned = BTreeMap::new();
        for operation in parsed.operations(&names, &deploy.definitions)? {
            let version = target_version(in_force.in_force(operation.name()), operation.class(), operation.body())?;
            let _first = pinned.insert(String::from(operation.name()), version);
        }
        let compiled = parsed.compile_with(&names, &deploy.definitions, &pinned)?;
        let mut applied = Vec::new();
        let mut refused = None;
        for (wall, command) in deploy.acts {
            if wall != project && wall != deploy.wall {
                return Err(Refusal::DeployWallForeign);
            }
            match self.apply(wall, wire::Act::of_command(command)).await? {
                Outcome::Applied(done) => applied.push(AppliedAnswer { wall: wall.to_string(), transaction: done.transaction().to_string() }),
                Outcome::Refused(done) => {
                    refused = Some(RefusedAnswer { wall: wall.to_string(), code: String::from(done.cause().code()), transaction: done.transaction().to_string(), units: done.blockers().iter().map(Uuid::to_string).collect() });
                    break;
                }
                Outcome::Repeated(done) => return Err(Refusal::Repeated(Repeat::new(done.cause(), done.first()))),
                Outcome::Unproven(refusal) => return Err(Refusal::Trigger(refusal)),
            }
        }
        let planned = self.planned(&opened_project, &opened_wall, &compiled, &deploy.definitions).await?;
        let status = if refused.is_some() { StatusCode::CONFLICT } else { StatusCode::OK };
        let done = refused.is_none() && planned.next.is_empty() && planned.sealing.is_empty();
        let answer = DeployAnswer { project: project.to_string(), wall: deploy.wall.to_string(), environment: String::from(deploy.target.word()), applied, refused, sealing: planned.sealing, next: planned.next, done };
        Ok(Reply { status, body: json!(answer) })
    }
}
