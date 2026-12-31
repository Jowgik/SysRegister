//! The steps of a sign-in, and the reason each one's act is recorded with.

use crate::token::IssuerKey;
use contract::refusal::Refusal;
use engine::refusal::Refusal as EngineRefusal;

/// A step of a sign-in: one act the usher signs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// The user's agent starts.
    Starts,
    /// The user's agent joins a role.
    Joins,
    /// The user's device key begins.
    Begins,
}

impl Step {
    /// The reason of this step's act, which names the issuer's key `key` the sign-in's ID token held under by the id the issuer gives it.
    /// The one writing of it: the act is made with it and the replay finds the key named by writing it again, so no text is parsed. It is
    /// the text the record holds, held to the transaction's own check of a reason.
    ///
    /// # Errors
    /// The transaction unit's refusal of the reason: a key id longer than a text holds, or one that holds a NUL byte.
    pub(super) fn under(&self, key: &IssuerKey) -> Result<String, Refusal> {
        let does = match self {
            Self::Starts => "an app user signs in for the first time",
            Self::Joins => "an app user joins a role of the token key",
            Self::Begins => "an app user's device key begins",
        };
        let reason = match key.kid() {
            Some(kid) => format!("{does}, the ID token checked under the issuer's key {kid}"),
            None => format!("{does}, the ID token checked under the issuer's one key, which has no id"),
        };
        Ok(transaction::stated_reason(&reason).map_err(EngineRefusal::from)?)
    }
}
