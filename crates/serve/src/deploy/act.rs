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
}

impl Act {
    /// The act's word on the wire.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::DeclareFacts => "declare_facts",
            Self::DeclareKind => "declare_kind",
            Self::Move => "move",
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
        } else {
            Err(Refusal::StepUnknown)
        }
    }
}
