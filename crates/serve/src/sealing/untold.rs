//! Why a line of the sealer is no `Told`.

/// Why a line of the sealer's standard output is no `Told`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Untold {
    /// The line is not text.
    NotText,
    /// The line is of no form `Told` writes.
    Unknown,
    /// The line has a form `Told` writes and its number is no whole number.
    NotANumber,
}
