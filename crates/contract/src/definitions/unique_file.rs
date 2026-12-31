//! One unique key of a kind as the definitions file writes it: an ordered list of fact names, each one fact the kind lists.

use serde::Deserialize;

/// One unique key of a kind as the file writes it: a fact name or an ordered list of fact names, one key over them together.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum UniqueKeyFile {
    /// One fact, unique on its own.
    Single(String),
    /// An ordered list of facts, unique together in the order written.
    Together(Vec<String>),
}

impl UniqueKeyFile {
    /// The fact names of the key, in the order written.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        match self {
            Self::Single(name) => vec![name.as_str()],
            Self::Together(names) => names.iter().map(String::as_str).collect(),
        }
    }
}
