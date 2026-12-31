//! Is the environment a wall belongs to.

pub mod body;
mod naming;
mod parsing;

use serde::{Deserialize, Serialize};

/// The environment a wall belongs to (ADR 0005 section 3). The requests a second its keys may make are the front's own settings
/// (`serve::RequestLimits`). Its name on the wire is its case's name in lower case, read and written by serde from this one declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Environment {
    /// A developer's sandbox: its own database.
    Sandbox,
    /// A product's live wall and Jowgik's platform wall: the other database.
    Live,
}

impl Environment {
    /// The name a key's id starts with, so a developer reading it sees its environment (ADR 0005 section 4).
    #[must_use]
    pub const fn key_prefix(&self) -> &'static str {
        match self {
            Self::Sandbox => "sreg_key_test_",
            Self::Live => "sreg_key_prod_",
        }
    }
}
