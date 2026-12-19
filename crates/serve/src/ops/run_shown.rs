//! A stored readiness run as the routes show it.

use super::readiness_bodies::{CheckAnswer, ReadinessRunAnswer};
use super::stored_run::StoredRun;

impl StoredRun {
    pub(super) fn answer(&self) -> ReadinessRunAnswer {
        ReadinessRunAnswer {
            id: self.id.clone(),
            version: self.version,
            opened_at: self.opened_at.clone(),
            closed_at: self.closed_at.clone(),
            checks: self.checks.iter().map(CheckAnswer::of).collect(),
        }
    }
}

impl CheckAnswer {
    pub(super) fn of(check: &CheckAnswer) -> Self {
        Self { number: check.number, outcome: check.outcome.clone(), words: check.words.clone() }
    }
}
