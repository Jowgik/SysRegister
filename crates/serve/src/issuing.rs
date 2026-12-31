//! The route that issues a wall.

use crate::front::Front;
use crate::reply::Reply;
use contract::refusal::Refusal;
use contract::wire::Environment;
use engine::writer::Clock;
use serde_json::json;

impl Front {
    /// `POST /v1/walls`: the engine issues a wall of this environment, which its first agent's founding act names. The issue is an act of
    /// the platform wall (`issue_stated`), applied before the wall can be founded or its id is answered, so a refused act issues no wall
    /// a caller can name (ADR 0023, Shape C).
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the key service cannot make the wall's key; the refusals of `issue_stated`.
    pub(crate) async fn foundation(&self, environment: Environment) -> Result<Reply, Refusal> {
        let wall = self.walls(&environment).foundation(Clock::System).await?.wall();
        self.issue_stated(wall, &environment).await?;
        Ok(Reply::ok(json!({"wall": wall.to_string(), "environment": environment})))
    }
}
