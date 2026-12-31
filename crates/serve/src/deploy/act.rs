//! What one step asks the developer to sign.

use contract::refusal::Refusal;

/// What one step asks the developer to sign, by its word on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// An act that declares the facts a step names.
    DeclareFacts,
    /// The project's act that declares a kind version.
    DeclareKind,
    /// The wall's act that moves to a kind version.
    Move,
    /// The wall's act that deprecates a kind the file no longer holds.
    Deprecate,
    /// The wall's act that puts a deprecated kind the file holds again back in force.
    Keep,
}

impl Act {
    /// The act's word on the wire.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::DeclareFacts => "declare_facts",
            Self::DeclareKind => "declare_kind",
            Self::Move => "move",
            Self::Deprecate => "deprecate",
            Self::Keep => "keep",
        }
    }

    /// The act a word names.
    ///
    /// # Errors
    /// `StepUnknown` for a word that is none.
    pub fn of(word: &str) -> Result<Self, Refusal> {
        if word == Self::DeclareFacts.word() {
            Ok(Self::DeclareFacts)
        } else if word == Self::DeclareKind.word() {
            Ok(Self::DeclareKind)
        } else if word == Self::Move.word() {
            Ok(Self::Move)
        } else if word == Self::Deprecate.word() {
            Ok(Self::Deprecate)
        } else if word == Self::Keep.word() {
            Ok(Self::Keep)
        } else {
            Err(Refusal::StepUnknown)
        }
    }
}
