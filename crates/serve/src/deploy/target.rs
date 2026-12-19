//! The environment a deploy moves.

use contract::refusal::Refusal;
use contract::wire::Environment;

/// The environment a deploy moves, as the developer names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// The developer's sandbox wall.
    Sandbox,
    /// The product's live wall.
    Production,
}

impl Target {
    /// The target's word on the wire.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Sandbox => "sandbox",
            Self::Production => "production",
        }
    }

    /// The target a word names.
    ///
    /// # Errors
    /// `TargetUnknown` for a word that is neither.
    pub fn of(word: &str) -> Result<Self, Refusal> {
        if word == Self::Sandbox.word() {
            Ok(Self::Sandbox)
        } else if word == Self::Production.word() {
            Ok(Self::Production)
        } else {
            Err(Refusal::TargetUnknown)
        }
    }

    /// The environment of the wall the target is.
    pub(crate) const fn environment(&self) -> Environment {
        match self {
            Self::Sandbox => Environment::Sandbox,
            Self::Production => Environment::Live,
        }
    }
}
