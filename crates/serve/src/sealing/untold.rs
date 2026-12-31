//! Why a line of the sealer is no `Told`.

use std::num::ParseIntError;
use std::str::Utf8Error;

/// Why a line of the sealer's standard output is no `Told`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Untold {
    /// The line is not text.
    NotText(Utf8Error),
    /// The line is of no form `Told` writes.
    Unknown,
    /// The line has a form `Told` writes and its number is no whole number.
    NotANumber(ParseIntError),
    /// The line starts as a signed head's and holds no signed head: a word missing or beyond, an environment or a wall that is none, or
    /// bytes of another length.
    NotAHead,
}
