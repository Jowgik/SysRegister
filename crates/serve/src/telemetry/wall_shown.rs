//! One wall's telemetry as the wire shows it.

use super::answers::{ClientAnswer, KeyTelemetryAnswer, RefusedProofAnswer, RequestAnswer, RouteTelemetryAnswer, WallTelemetryAnswer};
use super::wall_count::WallCount;
use base::id::Uuid;
use contract::refusal::Refusal;

impl WallCount {
    /// The telemetry of `wall` as the wire shows it, its requests `requests`, the lines its request log in the database holds: a wall's
    /// memory keeps no request a proof proved (`Telemetry::record`).
    pub(super) fn shown_logged(&self, wall: Uuid, requests: Vec<RequestAnswer>) -> Result<WallTelemetryAnswer, Refusal> {
        let mut answer = self.shown(Some(wall))?;
        answer.requests = requests;
        Ok(answer)
    }

    /// The wall's telemetry as the wire shows it, its requests those this memory keeps: the requests no proof proved.
    pub(super) fn shown(&self, wall: Option<Uuid>) -> Result<WallTelemetryAnswer, Refusal> {
        let mut routes = Vec::new();
        for (route, count) in &self.routes {
            routes.push(RouteTelemetryAnswer::of(route.as_ref(), count)?);
        }
        let mut keys = Vec::new();
        for ((key, agent), count) in &self.keys {
            keys.push(KeyTelemetryAnswer::of(*key, *agent, count)?);
        }
        let mut refused = Vec::new();
        for (code, count) in &self.refused {
            refused.push(RefusedProofAnswer { code: String::from(*code), refused: count.shown()? });
        }
        let mut clients = Vec::new();
        for (client, count) in &self.clients {
            clients.push(ClientAnswer { sent: String::from(client.sent()), name: client.name(), requests: count.shown()? });
        }
        let mut requests = Vec::new();
        for entry in self.log.iter().rev() {
            requests.push(RequestAnswer::try_from(entry)?);
        }
        Ok(WallTelemetryAnswer {
            wall: wall.map(|wall| wall.to_string()),
            routes,
            keys,
            refused_proofs: refused,
            clients,
            clients_beyond: self.clients_beyond.shown()?,
            requests,
        })
    }
}
