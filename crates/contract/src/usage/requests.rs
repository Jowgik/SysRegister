//! Folds the request ledger over a span.

use crate::usage::entry::Entry;
use crate::usage::line::Line;
use std::io::{Error, ErrorKind};

/// What was asked of a product in one span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requested {
    /// Reads served.
    pub(crate) reads: u64,
    /// Acts applied.
    pub(crate) acts: u64,
}

/// Folds the request ledger: reads and acts in the period.
pub(super) fn fold_requests(lines: &[Line], start_micros: i64, end_micros: i64) -> Result<Requested, Error> {
    let mut reads: u64 = 0;
    let mut acts: u64 = 0;
    for parsed in lines {
        let in_period = parsed.at_micros >= start_micros && parsed.at_micros < end_micros;
        match parsed.entry {
            Entry::Reads(value) => {
                if in_period {
                    reads = reads.checked_add(value).ok_or(Error::new(ErrorKind::InvalidData, "a usage meter overflowed"))?;
                }
            }
            Entry::Acts(value) => {
                if in_period {
                    acts = acts.checked_add(value).ok_or(Error::new(ErrorKind::InvalidData, "a usage meter overflowed"))?;
                }
            }
            Entry::Wake | Entry::Pause | Entry::Answered(_) => {
                return Err(Error::new(ErrorKind::InvalidData, "a usage entry is not a read or an act"));
            }
            Entry::CpuSeconds(_value) | Entry::EgressBytes(_value) | Entry::IngressBytes(_value) | Entry::Writes(_value) | Entry::HeadStoreBytes(_value) | Entry::GateTimeouts(_value) => {
                return Err(Error::new(ErrorKind::InvalidData, "a usage entry is not a read or an act"));
            }
        }
    }
    Ok(Requested { reads, acts })
}
