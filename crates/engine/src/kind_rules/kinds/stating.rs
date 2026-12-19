//! Names the atom of an act whose facts are judged.

/// Whose facts a `Subject::Stated` holds: the act's action, described by an operation kind, or its transaction, described by a
/// transaction kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stating {
    /// The act's action, described by the operation kind it calls.
    Action,
    /// The act's transaction, described by the transaction kind it names.
    Transaction,
    /// The act's trigger, described by the trigger kind the command names.
    Trigger,
}

impl Stating {
    /// The generic unit kind of the atom these facts belong to, the kind they are held to when the act names none of its own.
    #[must_use]
    pub const fn generic(self) -> unit::records::Generic {
        match self {
            Self::Action => unit::records::Generic::Operation,
            Self::Transaction => unit::records::Generic::Transaction,
            Self::Trigger => unit::records::Generic::Trigger,
        }
    }
}
