//! The signed reads of the telemetry.

use super::answers::{TelemetryAnswer, WallTelemetryAnswer};
use crate::grant::Reader;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use trigger::claim::Received;

impl Front {
    /// `GET /v1/walls/{wall}/telemetry`: the wall's telemetry, proven by a key of the wall or the portal's.
    pub(crate) async fn telemetry_of(&self, wall: Uuid, received: &Received) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _reader: Reader = self.proven_whole(&opened, received).await?;
        let walls = self.telemetry.walls.lock().await;
        let shown = match walls.get(&Some(wall)) {
            Some(count) => vec![count.shown(Some(wall))?],
            None => Vec::new(),
        };
        drop(walls);
        self.telemetry_answer(shown)
    }

    /// `GET /v1/platform/telemetry`: every wall's telemetry and the requests no proof proved, proven by the portal.
    pub(crate) async fn telemetry_all(&self, received: &Received) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        let walls = self.telemetry.walls.lock().await;
        let mut shown = Vec::new();
        for (wall, count) in walls.iter() {
            shown.push(count.shown(*wall)?);
        }
        drop(walls);
        self.telemetry_answer(shown)
    }

    /// The answer of a telemetry read over `walls`.
    fn telemetry_answer(&self, walls: Vec<WallTelemetryAnswer>) -> Result<Reply, Refusal> {
        let answer = TelemetryAnswer { since: self.telemetry.since, contract: contract::CONTRACT_VERSION, walls };
        Ok(Reply::ok(serde_json::json!(answer)))
    }
}
