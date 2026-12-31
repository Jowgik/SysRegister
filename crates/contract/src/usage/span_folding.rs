//! Folds every segment over one span.

use crate::usage::additive::fold_additive;
use crate::usage::answered::fold_answered;
use crate::usage::awake::fold_awake;
use crate::usage::last_at::LastAt;
use crate::usage::requests::fold_requests;
use crate::usage::segments::Segments;
use crate::usage::span::Span;
use crate::usage::totals::Totals;
use std::io::Error;
use std::time::Duration;

impl Segments {
    /// What `[start_micros, end_micros)` sums to, with the latest wake and pause at or before its end.
    pub(super) fn totals(&self, start_micros: i64, end_micros: i64) -> Result<Span, Error> {
        let mut totals = Totals::unknown();
        let (mut last_wake_at, mut last_pause_at) = (LastAt::Unknown, LastAt::Unknown);
        if let Some(lines) = &self.awake {
            let folded = fold_awake(lines, start_micros, end_micros)?;
            totals.spent = Some(folded.spent);
            last_wake_at = LastAt::held(folded.last_wake);
            last_pause_at = LastAt::held(folded.last_pause);
        }
        if let Some(lines) = &self.cpu {
            totals.cpu = Some(Duration::from_secs(fold_additive(lines, start_micros, end_micros)?));
        }
        if let Some(lines) = &self.egress {
            totals.egress = Some(fold_additive(lines, start_micros, end_micros)?);
        }
        if let Some(lines) = &self.ingress {
            totals.ingress = Some(fold_additive(lines, start_micros, end_micros)?);
        }
        if let Some(lines) = &self.request {
            totals.requested = Some(fold_requests(lines, start_micros, end_micros)?);
        }
        if let Some(lines) = &self.transaction {
            totals.writes = Some(fold_additive(lines, start_micros, end_micros)?);
        }
        if let Some(lines) = &self.head {
            totals.head_store = Some(fold_additive(lines, start_micros, end_micros)?);
        }
        if let Some(lines) = &self.answer {
            totals.answered = fold_answered(lines, start_micros, end_micros)?;
        }
        if let Some(lines) = &self.timeouts {
            totals.gate_timeouts = Some(fold_additive(lines, start_micros, end_micros)?);
        }
        Ok(Span { totals, last_wake_at, last_pause_at })
    }
}
