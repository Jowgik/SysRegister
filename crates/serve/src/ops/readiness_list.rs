//! The route that lists a wall's readiness runs.

use super::read_lines::read_lines;
use super::readiness_bodies::ReadinessRunsAnswer;
use super::service_dir::service_dir;
use super::stored_run::{READINESS_FILE, StoredRun};
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use serde_json::json;
use trigger::claim::Received;

impl Front {
    /// `GET /v1/walls/{wall}/readiness-runs`: the wall's runs, in the order appended.
    pub(crate) async fn readiness_list(&self, wall: Uuid, received: Received) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, &received).await?;
        let dir = service_dir(self)?;
        let stored: Vec<StoredRun> = read_lines(&dir, READINESS_FILE)?;
        let wall_text = wall.to_string();
        let mut runs = Vec::new();
        for run in &stored {
            if run.wall == wall_text {
                runs.push(run.answer());
            }
        }
        Ok(Reply::ok(json!(ReadinessRunsAnswer { runs })))
    }
}
