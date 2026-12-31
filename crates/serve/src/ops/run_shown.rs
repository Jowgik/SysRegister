//! A stored readiness run as the routes show it.

use super::readiness_bodies::ReadinessRunAnswer;
use super::stored_run::StoredRun;
use contract::refusal::Refusal;

impl StoredRun {
    /// The run as the wire shows it, its times as ISO 8601 UTC text.
    ///
    /// # Errors
    /// The refusal of a time past what the text shows.
    pub(super) fn answer(&self) -> Result<ReadinessRunAnswer, Refusal> {
        Ok(ReadinessRunAnswer {
            id: self.id.to_string(),
            version: self.version,
            opened_at: contract::answer::utc_text(self.opened_at)?,
            closed_at: Some(contract::answer::utc_text(self.closed_at)?),
            checks: self.checks.clone(),
        })
    }
}
