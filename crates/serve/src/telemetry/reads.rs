//! The signed reads of the telemetry.

use super::answers::{RequestAnswer, TelemetryAnswer, WallTelemetryAnswer};
use super::wall_count::WallCount;
use crate::grant::Reader;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use std::collections::BTreeMap;
use trigger::claim::Received;

impl Front {
    /// `GET /v1/walls/{wall}/telemetry`: the wall's telemetry, proven by a key of the wall or the portal's, its requests read from the
    /// wall's request log in the database and its gate timeouts folded from the wall's environment usage rows (docs/defects.md row 133).
    pub(crate) async fn telemetry_of(&self, wall: Uuid, received: &Received) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _reader: Reader = self.proven_whole(&opened, received).await?;
        let requests = self.wall_log(&opened).await?;
        let gate = match self.product_of(wall).await? {
            Some(product) => self.gate_timeouts(product, wall, &opened.environment).await?,
            None => BTreeMap::new(),
        };
        let remembered = {
            let walls = self.telemetry.walls.lock().await;
            walls.get(&Some(wall)).cloned()
        };
        let had = remembered.is_some();
        let mut count = match remembered {
            Some(held) => held,
            None => WallCount::new(),
        };
        let gate_empty = gate.is_empty();
        for (route, amount) in gate {
            count.gate_timeouts(route, amount);
        }
        let shown = if !had && requests.is_empty() && gate_empty {
            Vec::new()
        } else {
            vec![count.shown_logged(wall, requests)?]
        };
        Ok(self.telemetry_answer(shown))
    }

    /// `GET /v1/platform/telemetry`: every wall's telemetry and the requests no proof proved, proven by the portal. Each open wall's
    /// requests are read from its own request log, under that wall's own setting, and its gate timeouts from its environment usage rows; a
    /// wall whose open the front refused shows its counts alone, as no proof held on it.
    pub(crate) async fn telemetry_all(&self, received: &Received) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        let open: Vec<(Uuid, crate::opened::Opened)> = self
            .opened
            .lock()
            .await
            .iter()
            .filter_map(|(wall, opened)| match opened {
                Ok(open) => Some((*wall, open.clone())),
                Err(_refused) => None,
            })
            .collect();
        let mut logs: BTreeMap<Uuid, Vec<RequestAnswer>> = BTreeMap::new();
        for (wall, opened) in &open {
            let _none = logs.insert(*wall, self.wall_log(opened).await?);
        }
        let mut gate: BTreeMap<Uuid, BTreeMap<Option<String>, u64>> = BTreeMap::new();
        for (wall, opened) in &open {
            if let Some(product) = self.product_of(*wall).await? {
                let timeouts = self.gate_timeouts(product, *wall, &opened.environment).await?;
                if !timeouts.is_empty() {
                    let _previous = gate.insert(*wall, timeouts);
                }
            }
        }
        let remembered = self.telemetry.walls.lock().await.clone();
        let mut shown: BTreeMap<Option<Uuid>, WallTelemetryAnswer> = BTreeMap::new();
        for (wall, remembered_count) in remembered {
            let mut count = remembered_count;
            if let Some(held) = wall
                && let Some(timeouts) = gate.get(&held)
            {
                for (route, amount) in timeouts {
                    count.gate_timeouts(route.clone(), *amount);
                }
            }
            let answer = match wall.and_then(|held| logs.remove(&held).map(|requests| (held, requests))) {
                Some((held, requests)) => count.shown_logged(held, requests)?,
                None => count.shown(wall)?,
            };
            let _none = shown.insert(wall, answer);
        }
        for (wall, requests) in logs {
            let timeouts = gate.get(&wall);
            if !requests.is_empty() || timeouts.is_some() {
                let mut count = WallCount::new();
                if let Some(routes) = timeouts {
                    for (route, amount) in routes {
                        count.gate_timeouts(route.clone(), *amount);
                    }
                }
                let _none = shown.insert(Some(wall), count.shown_logged(wall, requests)?);
            }
        }
        Ok(self.telemetry_answer(shown.into_values().collect()))
    }

    /// The answer of a telemetry read over `walls`.
    fn telemetry_answer(&self, walls: Vec<WallTelemetryAnswer>) -> Reply {
        let answer = TelemetryAnswer { since: self.telemetry.since, contract: contract::CONTRACT_VERSION, walls };
        Reply::ok(serde_json::json!(answer))
    }
}
