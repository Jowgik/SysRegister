//! Folds the answer ledger over a span.

use crate::usage::entry::Entry;
use crate::usage::line::Line;
use std::io::{Error, ErrorKind};

/// What the front answered in one span: every request counted, and of them those answered 4xx and those answered 5xx.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    pub(crate) requests: u64,
    pub(crate) client_errors: u64,
    pub(crate) server_errors: u64,
}

/// One more of `count`.
fn one_more(count: u64) -> Result<u64, Error> {
    count.checked_add(1).ok_or(Error::new(ErrorKind::InvalidData, "a usage meter overflowed"))
}

/// Folds the answer ledger: the requests answered in `[start_micros, end_micros)` by the class of their status. A span that ends before
/// the ledger's first line was not counted, so it is `None`, never a zero (ADR 0008).
pub(super) fn fold_answered(lines: &[Line], start_micros: i64, end_micros: i64) -> Result<Option<Answered>, Error> {
    let mut answered = Answered { requests: 0, client_errors: 0, server_errors: 0 };
    let mut began = false;
    for parsed in lines {
        let status = match parsed.entry {
            Entry::Answered(status) => status,
            Entry::Wake
            | Entry::Pause
            | Entry::CpuSeconds(_)
            | Entry::EgressBytes(_)
            | Entry::IngressBytes(_)
            | Entry::Reads(_)
            | Entry::Acts(_)
            | Entry::Writes(_)
            | Entry::HeadStoreBytes(_)
            | Entry::GateTimeouts(_) => {
                return Err(Error::new(ErrorKind::InvalidData, "a usage entry is not an answered request"));
            }
        };
        began = began || parsed.at_micros < end_micros;
        if parsed.at_micros < start_micros || parsed.at_micros >= end_micros {
            continue;
        }
        answered.requests = one_more(answered.requests)?;
        if (400..=499).contains(&status) {
            answered.client_errors = one_more(answered.client_errors)?;
        }
        if (500..=599).contains(&status) {
            answered.server_errors = one_more(answered.server_errors)?;
        }
    }
    Ok(began.then_some(answered))
}
