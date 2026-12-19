//! The counting of one wall's requests, its memory bounded.

use super::entry::Entry;
use super::key_count::KeyCount;
use super::route_count::RouteCount;
use super::used::Used;
use super::wall_count::WallCount;
use base::id::Uuid;
use hyper::StatusCode;

/// The latest requests of a wall and route whose latencies the percentiles are taken over.
const WINDOW: usize = 1024;

/// The latest entries of a wall the per-request log holds.
const LOG: usize = 256;

/// The client names a wall counts apart; the requests of any further name are counted as beyond.
const CLIENTS: usize = 64;

impl WallCount {
    /// The request counted on its route, its client and its log.
    pub(super) fn request(&mut self, entry: &Entry, over_limit: bool) {
        let route = self.routes.entry(entry.route.clone()).or_insert_with(RouteCount::new);
        route.requests = route.requests.saturating_add(1);
        let class = route.classes.entry(entry.status / 100).or_insert(0);
        *class = class.saturating_add(1);
        if over_limit {
            route.over_limit = route.over_limit.saturating_add(1);
        }
        if entry.status == StatusCode::REQUEST_TIMEOUT.as_u16() {
            // The front answered nothing of it but the refusal, so its time is no latency of the route.
            route.timeouts = route.timeouts.saturating_add(1);
        } else {
            if route.window.len() >= WINDOW {
                let _oldest = route.window.pop_front();
            }
            route.window.push_back(entry.took);
        }
        if let Some(count) = self.clients.get_mut(&entry.client) {
            *count = count.saturating_add(1);
        } else if self.clients.len() < CLIENTS {
            let _none = self.clients.insert(entry.client.clone(), 1);
        } else {
            self.clients_beyond = self.clients_beyond.saturating_add(1);
        }
        if self.log.len() >= LOG {
            let _oldest = self.log.pop_front();
        }
        self.log.push_back(entry.clone());
    }

    /// A proof that held on this wall.
    pub(super) fn proven(&mut self, key: Uuid, agent: Uuid, used: &Used) {
        let limit = match used {
            Used::Within { limit, .. } | Used::Over { limit } => *limit,
        };
        let count = self.keys.entry((key, agent)).or_insert(KeyCount { proven: 0, within: 0, over: 0, peak: 0, limit });
        count.proven = count.proven.saturating_add(1);
        count.limit = limit;
        match used {
            Used::Within { count: made, .. } => {
                count.within = count.within.saturating_add(1);
                count.peak = count.peak.max(*made);
            }
            Used::Over { .. } => count.over = count.over.saturating_add(1),
        }
    }

    /// A proof refused with `code`.
    pub(super) fn refused(&mut self, code: &'static str) {
        let count = self.refused.entry(code).or_insert(0);
        *count = count.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::{Entry, WallCount};
    use crate::telemetry::client::Client;
    use std::time::{Duration, SystemTime};

    /// A request of one route answered `status` after `took`.
    fn answered(status: u16, took: Duration) -> Entry {
        Entry { id: base::id::issue(), at: SystemTime::UNIX_EPOCH, method: String::from("POST"), route: Some(String::from("POST /v1/walls")), status, took, of: None, client: Client::Unnamed }
    }

    /// A request whose body came too late is a timeout of its route and a 4xx, and its time, which is of no answer, moves no percentile.
    #[test]
    fn correct_a_late_body_is_a_timeout_of_its_route_and_no_latency() -> Result<(), String> {
        let mut count = WallCount::new();
        count.request(&answered(200, Duration::from_micros(700)), false);
        count.request(&answered(408, Duration::from_micros(1)), false);
        count.request(&answered(408, Duration::from_micros(1)), false);
        let shown = count.shown(None).map_err(|refusal| format!("the telemetry refused: {refusal:?}"))?;
        match shown.routes.as_slice() {
            [route] if route.requests == 3 && route.timeouts == 2 && route.window == 1 && route.p50 == Some(700) => Ok(()),
            other => Err(format!("one answer and two late bodies: want 3 requests, 2 timeouts and one latency of 700, got {other:?}")),
        }
    }
}
