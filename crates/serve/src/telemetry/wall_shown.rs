//! One wall's telemetry as the wire shows it.

use super::answers::{ClientAnswer, KeyTelemetryAnswer, RefusedProofAnswer, RequestAnswer, RouteTelemetryAnswer, StatusClassAnswer, WallTelemetryAnswer};
use super::latency::{micros, percentile};
use super::wall_count::WallCount;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire;
use std::time::Duration;

impl WallCount {
    /// The wall's telemetry as the wire shows it.
    pub(super) fn shown(&self, wall: Option<Uuid>) -> Result<WallTelemetryAnswer, Refusal> {
        let mut routes = Vec::new();
        for (route, count) in &self.routes {
            let mut classes = Vec::new();
            for (class, requests) in &count.classes {
                classes.push(StatusClassAnswer { class: format!("{class}xx"), requests: wire::counted(*requests)? });
            }
            let mut sorted: Vec<Duration> = count.window.iter().copied().collect();
            sorted.sort_unstable();
            routes.push(RouteTelemetryAnswer {
                route: route.clone(),
                requests: wire::counted(count.requests)?,
                classes,
                over_limit: wire::counted(count.over_limit)?,
                window: wire::counted(sorted.len())?,
                p50: percentile(&sorted, 50)?,
                p95: percentile(&sorted, 95)?,
                p99: percentile(&sorted, 99)?,
                timeouts: wire::counted(count.timeouts)?,
            });
        }
        let mut keys = Vec::new();
        for ((key, agent), count) in &self.keys {
            keys.push(KeyTelemetryAnswer {
                key: key.to_string(),
                agent: agent.to_string(),
                proven: wire::counted(count.proven)?,
                within: wire::counted(count.within)?,
                over_limit: wire::counted(count.over)?,
                peak: i64::from(count.peak),
                limit: i64::from(count.limit),
            });
        }
        let mut refused = Vec::new();
        for (code, count) in &self.refused {
            refused.push(RefusedProofAnswer { code: String::from(*code), refused: wire::counted(*count)? });
        }
        let mut clients = Vec::new();
        for (client, count) in &self.clients {
            clients.push(ClientAnswer { sent: String::from(client.sent()), name: client.name(), requests: wire::counted(*count)? });
        }
        let mut requests = Vec::new();
        for entry in self.log.iter().rev() {
            requests.push(RequestAnswer {
                id: entry.id.to_string(),
                at: micros(entry.at.duration_since(std::time::UNIX_EPOCH).map_err(|_before_1970| Refusal::ClockBeforeEpoch)?)?,
                method: entry.method.clone(),
                route: entry.route.clone(),
                status: i64::from(entry.status),
                took: micros(entry.took)?,
                agent: entry.of.map(|(_wall, _key, agent)| agent.to_string()),
                key: entry.of.map(|(_wall, key, _agent)| key.to_string()),
                sent: String::from(entry.client.sent()),
                client: entry.client.name(),
            });
        }
        Ok(WallTelemetryAnswer {
            wall: wall.map(|wall| wall.to_string()),
            routes,
            keys,
            refused_proofs: refused,
            clients,
            clients_beyond: wire::counted(self.clients_beyond)?,
            requests,
        })
    }
}
