//! What sealing a log did.

use seal::verify::Report;
use std::convert::Infallible;

/// What sealing a log did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The log holds together: this many heads were signed and written, none when every block was signed before.
    Signed(usize),
    /// The log does not hold together against the head signed last: nothing was signed, and the report names what is wrong.
    /// The sealer checks the chain alone and reads no row, so its report names no unit's refusal: `Infallible` has no value.
    Withheld(Report<Infallible>),
}
