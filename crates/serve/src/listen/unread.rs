//! Why a request's body was not read.

/// Why a request's body was not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unread {
    /// It ended before its end, or held what is no body.
    Broken,
    /// It is longer than the server takes.
    TooLong,
}
