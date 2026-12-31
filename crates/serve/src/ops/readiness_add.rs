//! The route that runs a readiness run.

use super::stored_run::StoredRun;
use crate::route::{Sent, body};
use crate::{Front, Reply};
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::wire::Environment;
use serde_json::json;
use trigger::claim::Received;

impl Front {
    /// `POST /v1/walls/{wall}/readiness-runs`: one run measured from the sandbox wall's sealed record and appended to the sandbox
    /// database's readiness runs table. Checks that the engine cannot measure are failed with their reason, never passed.
    pub(crate) async fn readiness_add(&self, wall: Uuid, received: &Received, body: &Sent<body::ReadinessAdd>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, received).await?;
        if opened.environment != Environment::Sandbox {
            return Err(Refusal::WallOfAnotherEnvironment);
        }
        let asked = body.read()?;
        if asked.version < 1 {
            return Err(Refusal::NumberNotWhole);
        }
        let opened_at = crate::now_micros()?;
        let checks = self.readiness_measured(&opened, asked.version, asked.suite_exit).await?;
        let closed_at = crate::now_micros()?;
        let run = StoredRun { wall, id: id::issue(), version: asked.version, opened_at, closed_at, checks };
        let answer = run.answer()?;
        self.readiness.append(&run).await?;
        Ok(Reply::ok(json!(answer)))
    }
}
