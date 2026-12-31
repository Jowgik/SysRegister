//! The route that lists a wall's readiness runs.

use super::readiness_bodies::ReadinessRunsAnswer;
use super::stored_run::StoredRun;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use serde_json::json;
use store::kept::First;
use store::stored::Cell;
use trigger::claim::Received;

impl Front {
    /// `GET /v1/walls/{wall}/readiness-runs`: the wall's runs, read from the sandbox database's readiness runs table in the order
    /// appended.
    pub(crate) async fn readiness_list(&self, wall: Uuid, received: &Received) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, received).await?;
        let stored: Vec<StoredRun> = self.readiness.read(First::Index, [Cell::Id(wall)]).await?;
        let mut runs = Vec::with_capacity(stored.len());
        for run in &stored {
            runs.push(run.answer()?);
        }
        Ok(Reply::ok(json!(ReadinessRunsAnswer { runs })))
    }
}
