//! Folds every segment over one span.

use crate::usage::additive::fold_additive;
use crate::usage::answered::fold_answered;
use crate::usage::awake::fold_awake;
use crate::usage::requests::fold_requests;
use crate::usage::segments::Segments;
use crate::usage::span::Span;
use crate::usage::totals::Totals;
use std::io::Error;

impl Segments {
    /// What `[start_micros, end_micros)` sums to, with the latest wake and pause at or before its end.
    pub(super) fn totals(&self, start_micros: i64, end_micros: i64) -> Result<Span, Error> {
        let mut totals = Totals::unknown();
        let (mut last_wake_at, mut last_pause_at) = (None, None);
        if let Some(lines) = &self.awake {
            let (awake, paused, wake, pause) = fold_awake(lines, start_micros, end_micros)?;
            totals.awake_seconds = Some(awake);
            totals.paused_seconds = Some(paused);
            last_wake_at = Some(wake);
            last_pause_at = Some(pause);
        }
        if let Some(lines) = &self.cpu {
            totals.cpu_seconds = Some(fold_additive(lines, start_micros, end_micros)?);
        }
        if let Some(lines) = &self.egress {
            totals.egress_bytes = Some(fold_additive(lines, start_micros, end_micros)?);
        }
        if let Some(lines) = &self.ingress {
            totals.ingress_bytes = Some(fold_additive(lines, start_micros, end_micros)?);
        }
        if let Some(lines) = &self.request {
            let (reads, acts) = fold_requests(lines, start_micros, end_micros)?;
            totals.reads = Some(reads);
            totals.acts = Some(acts);
        }
        if let Some(lines) = &self.transaction {
            totals.writes = Some(fold_additive(lines, start_micros, end_micros)?);
        }
        if let Some(lines) = &self.head {
            totals.head_store_bytes = Some(fold_additive(lines, start_micros, end_micros)?);
        }
        if let Some(lines) = &self.answer
            && let Some(answered) = fold_answered(lines, start_micros, end_micros)?
        {
            totals.requests = Some(answered.requests);
            totals.client_errors = Some(answered.client_errors);
            totals.server_errors = Some(answered.server_errors);
        }
        Ok(Span { totals, last_wake_at, last_pause_at })
    }
}
