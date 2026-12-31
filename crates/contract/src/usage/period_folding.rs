//! Folds the ledger over a period.

use crate::usage::day_spans::day_spans;
use crate::usage::entry::source_of;
use crate::usage::folded::{Day, Folded};
use crate::usage::ledger::Ledger;
use crate::usage::line::Line;
use crate::usage::segments::Segments;
use crate::usage::source::Source;
use crate::usage::span::Span;
use std::io::{Error, ErrorKind};

impl Ledger {
    /// Folds every source's events in `[start_micros, end_micros)`, and again over each UTC day of it (`day_spans`), every segment
    /// read once.
    ///
    /// # Errors
    /// `InvalidInput` when the period runs backwards; `InvalidData` for a malformed line, an entry in a segment of
    /// another source, a total that overflows or a day past the time's range; the file's own error when a segment cannot be read.
    pub fn fold(&self, start_micros: i64, end_micros: i64) -> Result<Folded, Error> {
        if start_micros > end_micros {
            return Err(Error::new(ErrorKind::InvalidInput, "a usage period ends before it starts"));
        }
        let segments = Segments {
            awake: self.parsed(&Source::AwakeLedger)?,
            cpu: self.parsed(&Source::CgroupCpu)?,
            egress: self.parsed(&Source::NetEgress)?,
            ingress: self.parsed(&Source::NetIngress)?,
            request: self.parsed(&Source::RequestLedger)?,
            transaction: self.parsed(&Source::TransactionLedger)?,
            head: self.parsed(&Source::HeadStore)?,
            answer: self.parsed(&Source::AnswerLedger)?,
            timeouts: self.parsed(&Source::GateTimeouts)?,
        };
        fold_segments(&segments, start_micros, end_micros)
    }

    /// Folds the events `lines` hold, one source's events each, as `fold` folds one directory's segments.
    ///
    /// # Errors
    /// As `fold`.
    pub fn fold_lines(lines: &[Line], start_micros: i64, end_micros: i64) -> Result<Folded, Error> {
        if start_micros > end_micros {
            return Err(Error::new(ErrorKind::InvalidInput, "a usage period ends before it starts"));
        }
        let (mut awake, mut cpu, mut egress, mut ingress) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let (mut request, mut transaction, mut head, mut answer, mut timeouts) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for line in lines {
            match source_of(&line.entry) {
                Source::AwakeLedger => awake.push(line.clone()),
                Source::CgroupCpu => cpu.push(line.clone()),
                Source::NetEgress => egress.push(line.clone()),
                Source::NetIngress => ingress.push(line.clone()),
                Source::RequestLedger => request.push(line.clone()),
                Source::TransactionLedger => transaction.push(line.clone()),
                Source::HeadStore => head.push(line.clone()),
                Source::AnswerLedger => answer.push(line.clone()),
                Source::GateTimeouts => timeouts.push(line.clone()),
            }
        }
        let collect = |lines: Vec<Line>| if lines.is_empty() { None } else { Some(lines) };
        let segments = Segments {
            awake: collect(awake),
            cpu: collect(cpu),
            egress: collect(egress),
            ingress: collect(ingress),
            request: collect(request),
            transaction: collect(transaction),
            head: collect(head),
            answer: collect(answer),
            timeouts: collect(timeouts),
        };
        fold_segments(&segments, start_micros, end_micros)
    }
}

/// Folds `segments` over the period and each UTC day.
fn fold_segments(segments: &Segments, start_micros: i64, end_micros: i64) -> Result<Folded, Error> {
    let Span { totals, last_wake_at, last_pause_at } = segments.totals(start_micros, end_micros)?;
    let mut days = Vec::new();
    for (start, end) in day_spans(start_micros, end_micros)? {
        // A day's latest wake and pause are not part of its history: the period's own are answered once.
        let Span { totals: day, last_wake_at: _day_wake, last_pause_at: _day_pause } = segments.totals(start, end)?;
        days.push(Day { start_micros: start, end_micros: end, totals: day });
    }
    Ok(Folded { totals, last_wake_at, last_pause_at, days })
}
