//! Folds one additive segment over a span.

use crate::usage::entry::amount;
use crate::usage::line::Line;
use std::io::{Error, ErrorKind};

/// Folds one additive segment, summing its deltas in the period.
pub(super) fn fold_additive(lines: &[Line], start_micros: i64, end_micros: i64) -> Result<u64, Error> {
    let mut total: u64 = 0;
    for parsed in lines {
        let Some(delta) = amount(&parsed.entry) else {
            return Err(Error::new(ErrorKind::InvalidData, "a usage entry is not an additive meter"));
        };
        if parsed.at_micros >= start_micros && parsed.at_micros < end_micros {
            total = total.checked_add(delta).ok_or(Error::new(ErrorKind::InvalidData, "a usage meter overflowed"))?;
        }
    }
    Ok(total)
}
