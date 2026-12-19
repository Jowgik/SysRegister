//! What an outcome is.

/// Applied, or refused with its cause. Absence of a cause is the Applied case, never a missing value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome<C> {
    /// It changed what it says.
    Applied,
    /// It was refused, and moved nothing.
    Refused(C),
}
