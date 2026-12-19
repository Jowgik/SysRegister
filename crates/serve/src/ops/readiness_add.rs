//! The route that runs a readiness run.

use super::append_line::append_line;
use super::readiness_bodies::{CheckAnswer, ReadinessBody, ReadinessRunAnswer};
use super::service_dir::service_dir;
use super::stored_run::{READINESS_FILE, StoredRun};
use crate::{Front, Reply};
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::wire::{self, Environment};
use serde_json::json;
use trigger::claim::Received;

impl Front {
    /// `POST /v1/walls/{wall}/readiness-runs`: one run measured from the sandbox wall's sealed record. Checks that the
    /// engine cannot measure are failed with their reason, never passed.
    pub(crate) async fn readiness_add(&self, wall: Uuid, received: Received, body: &[u8]) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, &received).await?;
        if opened.environment != Environment::Sandbox {
            return Err(Refusal::WallOfAnotherEnvironment);
        }
        let dir = service_dir(self)?;
        let asked: ReadinessBody = wire::json(body)?;
        if asked.version < 1 {
            return Err(Refusal::NumberNotWhole);
        }
        let opened_at = crate::now_micros()?;
        let checks = self.readiness_measured(&opened, asked.version, asked.suite_exit).await?;
        let closed_at = crate::now_micros()?;
        let opened_text = contract::answer::utc_text(opened_at)?;
        let closed_text = contract::answer::utc_text(closed_at)?;
        let id = id::issue().to_string();
        let line = StoredRun { wall: wall.to_string(), id: id.clone(), version: asked.version, opened_at: opened_text.clone(), closed_at: Some(closed_text.clone()), checks: checks.iter().map(CheckAnswer::of).collect() };
        append_line(&dir, READINESS_FILE, &line)?;
        let answer = ReadinessRunAnswer { id, version: asked.version, opened_at: opened_text, closed_at: Some(closed_text), checks };
        Ok(Reply::ok(json!(answer)))
    }
}
