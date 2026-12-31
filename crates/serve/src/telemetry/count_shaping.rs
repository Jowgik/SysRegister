//! Shapes the counts of one route and of one key as the wire shows them.

use super::answers::{KeyTelemetryAnswer, RouteTelemetryAnswer, StatusClassAnswer};
use super::key_count::KeyCount;
use super::latency::percentile;
use super::route_count::RouteCount;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire;
use std::time::Duration;

impl RouteTelemetryAnswer {
    /// The counts `count` of the route `route`, none for the requests no route has.
    ///
    /// # Errors
    /// `CountBeyondRange` for a count or a latency the wire cannot show.
    pub(super) fn of(route: Option<&String>, count: &RouteCount) -> Result<Self, Refusal> {
        let mut classes = Vec::new();
        for (class, requests) in &count.classes {
            classes.push(StatusClassAnswer { class: format!("{class}xx"), requests: requests.shown()? });
        }
        let mut sorted: Vec<Duration> = count.window.iter().copied().collect();
        sorted.sort_unstable();
        Ok(Self {
            route: route.cloned(),
            requests: count.requests.shown()?,
            classes,
            over_limit: count.over_limit.shown()?,
            window: wire::counted(sorted.len())?,
            p50: percentile(&sorted, 50)?,
            p95: percentile(&sorted, 95)?,
            p99: percentile(&sorted, 99)?,
            timeouts: count.timeouts.shown()?,
        })
    }
}

impl KeyTelemetryAnswer {
    /// The counts `count` of the key `key`, under the agent `agent` it proved for.
    ///
    /// # Errors
    /// `CountBeyondRange` for a count the wire cannot show.
    pub(super) fn of(key: Uuid, agent: Uuid, count: &KeyCount) -> Result<Self, Refusal> {
        Ok(Self {
            key: key.to_string(),
            agent: agent.to_string(),
            proven: count.proven.shown()?,
            within: count.within.shown()?,
            over_limit: count.over.shown()?,
            peak: i64::from(count.peak),
            limit: count.limit.map(i64::from),
        })
    }
}
