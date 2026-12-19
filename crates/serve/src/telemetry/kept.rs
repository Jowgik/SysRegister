//! The front's telemetry, held since the front started.

use super::wall_count::WallCount;
use base::id::Uuid;
use std::collections::BTreeMap;
use tokio::sync::Mutex;

/// The front's telemetry: the time it started counting, and each wall's counts, the requests no proof proved under none.
#[derive(Debug)]
pub struct Telemetry {
    pub(super) since: i64,
    pub(super) walls: Mutex<BTreeMap<Option<Uuid>, WallCount>>,
}

impl Telemetry {
    /// Telemetry counting from `since`, in microseconds.
    #[must_use]
    pub fn new(since: i64) -> Self {
        Self { since, walls: Mutex::new(BTreeMap::new()) }
    }
}
