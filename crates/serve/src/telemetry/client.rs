//! The client a request names.

use hyper::header::HeaderValue;

/// The characters of a client's name that are kept.
const CLIENT_LONGEST: usize = 128;

/// The client a request names in its `user-agent` header.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Client {
    /// The header's text, at most `CLIENT_LONGEST` characters.
    Named(String),
    /// The request sent no `user-agent` header.
    Unnamed,
    /// The header holds bytes that are not visible text.
    NotText,
}

impl Client {
    /// The client of a request's `user-agent` header.
    #[must_use]
    pub fn of(header: Option<&HeaderValue>) -> Self {
        match header {
            None => Self::Unnamed,
            Some(value) => match value.to_str() {
                Ok(text) => Self::Named(text.chars().take(CLIENT_LONGEST).collect()),
                Err(_not_text) => Self::NotText,
            },
        }
    }

    /// What the request sent, as the wire names it.
    pub(super) const fn sent(&self) -> &'static str {
        match self {
            Self::Named(_) => "named",
            Self::Unnamed => "none",
            Self::NotText => "not text",
        }
    }

    /// The name, when the request sent one as text.
    pub(super) fn name(&self) -> Option<String> {
        match self {
            Self::Named(name) => Some(name.clone()),
            Self::Unnamed | Self::NotText => None,
        }
    }
}
