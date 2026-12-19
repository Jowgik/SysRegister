//! The route that issues a wall.

use crate::front::Front;
use crate::pending::Pending;
use crate::reply::Reply;
use contract::refusal::Refusal;
use contract::wire::Environment;
use engine::writer::Clock;
use serde_json::json;

impl Front {
    /// `POST /v1/walls`: the engine issues a wall of this environment, which its first agent's founding act names.
    pub(crate) async fn foundation(&self, environment: Environment) -> Result<Reply, Refusal> {
        let foundation = self.walls(&environment).foundation(Clock::System).await?;
        let wall = foundation.wall();
        let _none = self.pending.lock().await.insert(wall, Pending { environment: environment.clone(), foundation });
        Ok(Reply::ok(json!({"wall": wall.to_string(), "environment": environment})))
    }
}
