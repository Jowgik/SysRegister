//! What a command names for one part of its act.

/// What a command names for one part of its act, held as its own case: the kind its trigger or its transaction is realized under, or
/// the operation kind its act calls; or none, for a trigger or a transaction under the generic kind of its atom (design.md section
/// 4, "Generic unit kinds"), which names no attribute, and for an act that calls no operation kind. No Option stands for "none named".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Realized<T> {
    /// The kind, or the call, named.
    Kind(T),
    /// None is named: the generic kind of the atom.
    Generic,
}

impl<T> Realized<T> {
    /// The case, borrowing what it names.
    #[must_use]
    pub const fn as_ref(&self) -> Realized<&T> {
        match self {
            Self::Kind(kind) => Realized::Kind(kind),
            Self::Generic => Realized::Generic,
        }
    }

    /// The case, with what it names made into `made` of it.
    #[must_use]
    pub fn map<U>(self, made: impl FnOnce(T) -> U) -> Realized<U> {
        match self {
            Self::Kind(kind) => Realized::Kind(made(kind)),
            Self::Generic => Realized::Generic,
        }
    }
}
