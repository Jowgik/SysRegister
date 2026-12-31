//! Connections the product's gate ended at a deadline, counted in the telemetry of each wall of the product (docs/defects.md row 133),
//! under the route and wall the timed-out request head named when it named them, and under no route when it named none.

use crate::Front;
use crate::usage_store::{self, Counting};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::usage::Entry;
use contract::wire::Environment;
use std::collections::BTreeMap;

impl Front {
    /// The connections the product's gate ended at a deadline, counted by the route each request head named, in the usage rows of
    /// `environment`: those that count the whole product and those that count `wall`; rows of another wall are not among them. A row
    /// whose head named no route is held under no route.
    ///
    /// # Errors
    /// `CountBeyondRange` when a route's sum does not fit the wire's count; the engine's refusal of the read.
    pub(super) async fn gate_timeouts(&self, product: Uuid, wall: Uuid, environment: &Environment) -> Result<BTreeMap<Option<String>, u64>, Refusal> {
        let rows = usage_store::rows(self.usage_rows(environment), product).await?;
        let mut routes: BTreeMap<Option<String>, u64> = BTreeMap::new();
        for row in rows {
            let counts = match row.counting() {
                Counting::Product => true,
                Counting::Wall(of) => *of == wall,
            };
            if counts
                && let Entry::GateTimeouts(amount) = row.entry()
            {
                let key = row.route().map(str::to_owned);
                let total = routes.entry(key).or_insert(0);
                let sum = (*total).checked_add(*amount).ok_or_else(contract::wire::count::beyond_range)?;
                *total = sum;
            }
        }
        Ok(routes)
    }
}
