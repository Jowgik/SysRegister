//! Is the environment a wall belongs to.

pub mod body;
mod naming;
mod parsing;

use serde::{Deserialize, Serialize};

/// The environment a wall belongs to (ADR 0005 section 3), and the settings that differ by it (section 6): one code path, the numbers
/// by environment. Its name on the wire is its case's name in lower case, read and written by serde from this one declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Environment {
    /// A developer's sandbox: its own database.
    Sandbox,
    /// A product's live wall and Jowgik's platform wall: the other database.
    Live,
}

impl Environment {
    /// Requests a second a key may make (ADR 0005 section 6: sandbox 25, live 100).
    #[must_use]
    pub const fn requests_a_second(&self) -> u32 {
        match self {
            Self::Sandbox => 25,
            Self::Live => 100,
        }
    }

    /// The name a key's id starts with, so a developer reading it sees its environment (ADR 0005 section 4).
    #[must_use]
    pub const fn key_prefix(&self) -> &'static str {
        match self {
            Self::Sandbox => "sreg_key_test_",
            Self::Live => "sreg_key_prod_",
        }
    }
}
