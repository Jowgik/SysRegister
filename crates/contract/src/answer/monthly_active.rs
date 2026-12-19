//! Puts the measured monthly active users in a usage answer.

use crate::answer::usage::{UsageAnswer, UsageMeterAnswer};

/// Where the `monthlyActiveUsers` meter comes from: the record itself, the distinct agents that signed an applied act on the product's
/// live walls in the month, read from the stored triggers and transactions (`serve::active`). Named once, for every answer that shows it.
pub const MONTHLY_ACTIVE_SOURCE: &str = "engine:signed-acts";

impl UsageAnswer {
    /// The answer with `monthlyActiveUsers` measured at `count`, the distinct agents the record counts for the wall's product in the
    /// answer's period, measured at the answer's end. The one maker of a measured monthly active users meter.
    #[must_use]
    pub fn with_monthly_active_users(self, count: u64) -> Self {
        let monthly_active_users = UsageMeterAnswer {
            value: Some(serde_json::Number::from(count)),
            unit: String::from("count"),
            status: String::from("measured"),
            source: String::from(MONTHLY_ACTIVE_SOURCE),
            measured_at: self.period.end.clone(),
        };
        Self { monthly_active_users, ..self }
    }
}
