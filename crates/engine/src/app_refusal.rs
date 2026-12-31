//! A refusal the application declares, owned apart from the engine's rule refusals.
//!
//! An app-declared refusal is not a refused transaction of a rule (`engine::cause::Cause`): the app states its own reason and
//! the engine records it with the actor that declared it and the count, first time and last time of its declarations. This
//! module is its one owner and typed engine path (`Refusals::app_declared`). The design does not yet name a durable row or a
//! writer/HTTP path for it, so no store table is made here; see the lane report for the blocker and the store step to
//! coordinate.

use base::id::Uuid;

/// One app-declared refusal, as the owner holds it: its actor, reason, how many times it was declared, and the first and last
/// declaration times.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppRefusal {
    actor: Uuid,
    reason: String,
    count: i64,
    first_time: i64,
    last_time: i64,
}

impl AppRefusal {
    /// The agent that declared the refusal.
    #[must_use]
    pub const fn actor(&self) -> Uuid {
        self.actor
    }

    /// The reason the app stated, checked by the one check of a transaction's reason.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }

    /// How many times the app declared this refusal.
    #[must_use]
    pub const fn count(&self) -> i64 {
        self.count
    }

    /// The writer's time of the first declaration.
    #[must_use]
    pub const fn first_time(&self) -> i64 {
        self.first_time
    }

    /// The writer's time of the latest declaration.
    #[must_use]
    pub const fn last_time(&self) -> i64 {
        self.last_time
    }

    /// One declaration record made by the refusal owner (`crate::memory::Refusals`).
    #[must_use]
    pub(crate) fn declared(actor: Uuid, reason: String, count: i64, first_time: i64, last_time: i64) -> Self {
        Self { actor, reason, count, first_time, last_time }
    }
}


