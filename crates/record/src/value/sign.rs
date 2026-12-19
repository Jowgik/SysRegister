//! The side of zero an amount is on.

/// Which side of zero an amount is on, named so no caller compares against a literal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sign {
    /// Below zero: owed.
    Negative,
    /// Exactly zero, a stated value (rule 3).
    Zero,
    /// Above zero: held.
    Positive,
}
