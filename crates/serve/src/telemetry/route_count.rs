//! One route's counts on one wall.

use super::count::Count;
use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

/// One route's counts on one wall.
#[derive(Debug, Clone)]
pub struct RouteCount {
    pub(super) requests: Count,
    /// Requests by the hundreds digit of their status.
    pub(super) classes: BTreeMap<u16, Count>,
    pub(super) over_limit: Count,
    /// Requests whose body did not come within the front's read deadline, and connections the product's gate ended at a deadline.
    pub(super) timeouts: Count,
    pub(super) window: VecDeque<Duration>,
}

impl RouteCount {
    pub(super) const fn new() -> Self {
        Self { requests: Count::none(), classes: BTreeMap::new(), over_limit: Count::none(), timeouts: Count::none(), window: VecDeque::new() }
    }
}
