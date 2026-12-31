//! The reason an update of a wall's kinds is made for.

/// What the act of an update whose caller stated no reason is signed with: the word of the case, never a reason written for the caller.
const UNSTATED: &str = "reason_unstated";

/// The reason an update is made for: the caller's own words, or that a caller written before the reason was asked stated none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateReason {
    /// The caller's words, held to the one rule of a reason (`transaction::stated_reason`).
    Stated(String),
    /// The caller stated none.
    Unstated,
}

impl UpdateReason {
    /// The reason the caller states as `text`. The word an unstated reason is recorded by states none.
    ///
    /// # Errors
    /// The one rule of a reason (`transaction::stated_reason`).
    pub fn stated(text: &str) -> Result<Self, transaction::refusal::Refusal> {
        Ok(Self::recorded(&transaction::stated_reason(text)?))
    }

    /// The reason an act holds as `text`.
    #[must_use]
    pub fn recorded(text: &str) -> Self {
        if text == UNSTATED { Self::Unstated } else { Self::Stated(text.to_owned()) }
    }

    /// The text an act made for this reason is signed with, which `recorded` reads back.
    #[must_use]
    pub const fn text(&self) -> &str {
        match self {
            Self::Stated(text) => text.as_str(),
            Self::Unstated => UNSTATED,
        }
    }

    /// The caller's words, none when it stated none.
    #[must_use]
    pub const fn words(&self) -> Option<&str> {
        match self {
            Self::Stated(text) => Some(text.as_str()),
            Self::Unstated => None,
        }
    }
}
