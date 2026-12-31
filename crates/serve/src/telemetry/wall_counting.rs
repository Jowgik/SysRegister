//! The counting of one wall's requests, its memory bounded.

use super::count::Count;
use super::entry::Entry;
use super::key_count::KeyCount;
use super::route_count::RouteCount;
use super::used::Used;
use super::wall_count::WallCount;
use crate::caller::Caller;
use base::limits::{TELEMETRY_CLIENTS, TELEMETRY_LATENCIES, TELEMETRY_LOG_ENTRIES};
use contract::refusal::{Answered, RefusalClass};

impl WallCount {
    /// `amount` connections the product's gate ended at a deadline counted as timeouts of `route`, none when the request head named no
    /// route (docs/defects.md row 133).
    pub(super) fn gate_timeouts(&mut self, route: Option<String>, amount: u64) {
        let count = self.routes.entry(route).or_insert_with(RouteCount::new);
        count.timeouts.add(amount);
    }

    /// The request counted on its route, its client and its log.
    pub(super) fn request(&mut self, entry: &Entry, over_limit: bool) {
        let route = self.routes.entry(entry.route.clone()).or_insert_with(RouteCount::new);
        route.requests.add_one();
        route.classes.entry(entry.status / 100).or_insert(Count::none()).add_one();
        if over_limit {
            route.over_limit.add_one();
        }
        if entry.status == Answered::Refused(RefusalClass::Slow).status().as_u16() {
            // The front answered nothing of it but the refusal, so its time is no latency of the route.
            route.timeouts.add_one();
        } else {
            if route.window.len() >= TELEMETRY_LATENCIES {
                let _oldest = route.window.pop_front();
            }
            route.window.push_back(entry.took);
        }
        if let Some(count) = self.clients.get_mut(&entry.client) {
            count.add_one();
        } else if self.clients.len() < TELEMETRY_CLIENTS {
            self.clients.entry(entry.client.clone()).or_insert(Count::none()).add_one();
        } else {
            self.clients_beyond.add_one();
        }
    }

    /// The request kept in the list of the requests no proof proved, its latest `TELEMETRY_LOG_ENTRIES` only: a request a proof proved is
    /// kept in the request log of the database instead (`Front::logged_lines`).
    pub(super) fn logged(&mut self, entry: Entry) {
        if self.log.len() >= TELEMETRY_LOG_ENTRIES {
            let _oldest = self.log.pop_front();
        }
        self.log.push_back(entry);
    }

    /// A proof that held on this wall, for `caller`.
    pub(super) fn proven(&mut self, caller: &Caller, used: &Used) {
        let limit = used.limit();
        let count = self.keys.entry((caller.key(), caller.agent())).or_insert(KeyCount { proven: Count::none(), within: Count::none(), over: Count::none(), peak: 0, limit });
        count.proven.add_one();
        count.limit = limit;
        match used {
            Used::Within { count: made, .. } | Used::Unlimited { count: made } => {
                count.within.add_one();
                count.peak = count.peak.max(*made);
            }
            Used::Over { .. } => count.over.add_one(),
        }
    }

    /// A proof refused with `code`.
    pub(super) fn refused(&mut self, code: &'static str) {
        self.refused.entry(code).or_insert(Count::none()).add_one();
    }
}

#[cfg(test)]
mod tests {
    use super::{Entry, WallCount};
    use crate::telemetry::client::Client;
    use std::time::{Duration, SystemTime};
    use support::failure::Failure;

    /// A request of one route answered `status` after `took`.
    fn answered(status: u16, took: Duration) -> Entry {
        Entry { id: base::id::issue(), at: SystemTime::UNIX_EPOCH, method: String::from("POST"), route: Some(String::from("POST /v1/walls")), status, took, of: None, client: Client::Unnamed }
    }

    /// A request whose body came too late is a timeout of its route and a 4xx, and its time, which is of no answer, moves no percentile.
    #[test]
    fn correct_a_late_body_is_a_timeout_of_its_route_and_no_latency() -> Result<(), Failure> {
        let mut count = WallCount::new();
        count.request(&answered(200, Duration::from_micros(700)), false);
        count.request(&answered(408, Duration::from_micros(1)), false);
        count.request(&answered(408, Duration::from_micros(1)), false);
        let shown = count.shown(None)?;
        match shown.routes.as_slice() {
            [route] if route.requests == 3 && route.timeouts == 2 && route.window == 1 && route.p50 == Some(700) => Ok(()),
            other => Err(Failure::missing("one route of 3 requests, 2 timeouts and one latency of 700", other)),
        }
    }
}
