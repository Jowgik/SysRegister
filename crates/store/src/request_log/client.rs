//! The client a request names, as the front reads it and as the request log keeps it.

use base::refusal::Refusal;

/// The word of a client the request named.
const NAMED: &str = "named";
/// The word of a request that sent no `user-agent` header.
const NONE: &str = "none";
/// The word of a header that is not visible text.
const NOT_TEXT: &str = "not text";

/// The client a request names in its `user-agent` header.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Client {
    /// The header's text, as much of it as the front keeps.
    Named(String),
    /// The request sent no `user-agent` header.
    Unnamed,
    /// The header holds bytes that are not visible text.
    NotText,
}

impl Client {
    /// What the request sent, as the wire names it and the request log keeps it: the one home of the three words.
    #[must_use]
    pub const fn sent(&self) -> &'static str {
        match self {
            Self::Named(_) => NAMED,
            Self::Unnamed => NONE,
            Self::NotText => NOT_TEXT,
        }
    }

    /// The name, when the request sent one as text.
    #[must_use]
    pub fn name(&self) -> Option<String> {
        match self {
            Self::Named(name) => Some(name.clone()),
            Self::Unnamed | Self::NotText => None,
        }
    }

    /// The client a line of the request log keeps: its word and its name, read back as `sent` and `name` wrote them.
    ///
    /// # Errors
    /// `StoredKindMismatch` for a word that is none of the three, a name kept beside a word that has none, or no name beside `named`.
    pub fn stored(sent: &str, name: Option<&str>) -> Result<Self, Refusal> {
        match (sent, name) {
            (NAMED, Some(name)) => Ok(Self::Named(name.to_owned())),
            (NONE, None) => Ok(Self::Unnamed),
            (NOT_TEXT, None) => Ok(Self::NotText),
            (_word, _name) => Err(Refusal::StoredKindMismatch),
        }
    }
}
