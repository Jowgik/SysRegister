//! The front's rows in its product's usage table (`usage_store`), each in the database of the environment its wall is in.

use crate::clock::now_micros;
use crate::error_stream::named;
use crate::front::Front;
use crate::usage_store::{self, Counting, UsageRecord};
use crate::{ops, telemetry};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::usage::Entry;
use contract::wire::Environment;
use engine::kept::Table;
use hyper::StatusCode;

impl Front {
    /// The usage table of `environment`, in the database its walls are in.
    pub(crate) const fn usage_rows(&self, environment: &Environment) -> &Table<UsageRecord> {
        match environment {
            Environment::Sandbox => &self.sandbox_usage,
            Environment::Live => &self.live_usage,
        }
    }

    /// Whether the front counts the request `seen` as a read, an act or neither, per its route, and appends its row once its reply is
    /// decided, on the wall its first proof held on. An append that fails is written to the error stream and the reply stands: the
    /// engine's outcome is never changed by a counter.
    pub(crate) async fn counted_usage(&self, seen: &telemetry::Seen, counted: ops::Counted) {
        let entry = match counted {
            ops::Counted::None => return,
            ops::Counted::Reads => Entry::Reads(1),
            ops::Counted::Acts => Entry::Acts(1),
        };
        self.recorded_of(seen, entry).await;
    }

    /// The request `seen`, answered `status`, counted in the usage table when a proven key made it within its limit: what its requests a
    /// day are folded from (ADR 0008). A request no key proved and one over its key's limit add no row, so nobody grows the table past the
    /// limit of a key they hold; the telemetry counts both.
    pub(crate) async fn count_answered(&self, seen: &telemetry::Seen, status: StatusCode) {
        if seen.within_limit() {
            self.recorded_of(seen, Entry::Answered(status.as_u16())).await;
        }
    }

    /// The transaction applied on `wall` of `environment` counted as one write; the act's own outcome is already the engine's and a
    /// failed counter never changes it.
    pub(crate) async fn count_write(&self, wall: Uuid, environment: &Environment) {
        self.recorded(wall, environment, Entry::Writes(1)).await;
    }

    /// `entry` recorded on the wall the first proof of `seen` held on; nothing for a request no proof held for. A wall that is not open is
    /// named on the error stream and its row is not counted.
    async fn recorded_of(&self, seen: &telemetry::Seen, entry: Entry) {
        let Some(wall) = seen.wall() else { return };
        match self.opened(wall).await {
            Ok(opened) => self.recorded(wall, &opened.environment, entry).await,
            // Non-fatal: the request's outcome is decided, and a counter never changes it.
            Err(refused) => named(format_args!("usage: the wall {wall} is not open, so {entry:?} was not counted: {refused:?}")),
        }
    }

    /// One row of `wall`, its append's failure named on the error stream.
    async fn recorded(&self, wall: Uuid, environment: &Environment, entry: Entry) {
        if let Err(refused) = self.appended(wall, environment, entry).await {
            // Non-fatal: the act or the read stands whatever its counter does; the row that failed is not counted later.
            named(format_args!("usage: a row of the wall {wall} was not appended: {refused:?}"));
        }
    }

    /// One row of `wall` under the product the platform wall states it of. A wall of no product (the platform wall, a wall founded alone)
    /// has no row, so its meters stay unknown, never a zero.
    async fn appended(&self, wall: Uuid, environment: &Environment, entry: Entry) -> Result<(), Refusal> {
        let Some(product) = self.product_of(wall).await? else { return Ok(()) };
        let row = UsageRecord::new(product, Counting::Wall(wall), environment.clone(), now_micros()?, entry);
        Ok(usage_store::record(self.usage_rows(environment), &row).await?)
    }
}
