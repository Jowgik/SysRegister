//! What checking the chain alone gave.

use super::intact::Intact;
use super::report::Report;
use std::convert::Infallible;

/// What checking the chain alone gave: an intact chain, or the report that names what is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Nothing was found: the verified chain.
    Intact(Intact),
    /// Something was found: the report. The chain alone reads no row, so it names no unit's refusal: `Infallible` has no
    /// value.
    Tampered(Report<Infallible>),
}
