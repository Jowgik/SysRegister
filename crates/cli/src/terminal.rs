//! Why what a person or a program gives on stdin was not read, or a word to the person not shown.

use std::fmt;
use std::io::ErrorKind;

/// What failed of the command's own streams: what the system said of each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Terminal {
    /// The body `sign-platform` signs cannot be read from stdin.
    Body(ErrorKind),
    /// The authenticator code cannot be read from stdin.
    Code(ErrorKind),
    /// The person cannot be told what to do: stderr did not take it.
    Untold(ErrorKind),
}

impl fmt::Display for Terminal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Body(why) => write!(f, "the body on stdin cannot be read: {why}"),
            Self::Code(why) => write!(f, "the authenticator code cannot be read from stdin: {why}"),
            Self::Untold(why) => write!(f, "what to do next cannot be written to stderr: {why}"),
        }
    }
}
