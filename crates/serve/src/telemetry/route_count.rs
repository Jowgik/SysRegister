//! One route's counts on one wall.

use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

/// One route's counts on one wall.
#[derive(Debug)]
pub struct RouteCount {
    pub(super) requests: usize,
    /// Requests by the hundreds digit of their status.
    pub(super) classes: BTreeMap<u16, usize>,
    pub(super) over_limit: usize,
    /// Requests whose body did not come within the front's read deadline.
    pub(super) timeouts: usize,
    pub(super) window: VecDeque<Duration>,
}

impl RouteCount {
    pub(super) const fn new() -> Self {
        Self { requests: 0, classes: BTreeMap::new(), over_limit: 0, timeouts: 0, window: VecDeque::new() }
    }
}
