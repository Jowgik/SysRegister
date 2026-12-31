//! Why a file that holds a credential was not read or not written: an operator's key file, a developer's secret key, or the console's
//! session. No case holds what the file holds.

use contract::key_file;
use serde_json::error::Category;
use std::fmt;
use std::io::ErrorKind;

/// Why a credential's file was not read.
#[derive(Debug)]
pub enum Unread {
    /// The key file cannot be read, or is not a key file: its own refusal.
    KeyFile(key_file::Refusal),
    /// The file that holds the secret key cannot be read: what the system said.
    Secret(ErrorKind),
    /// This user is not signed in to the console: there is no session file.
    NotSignedIn,
    /// The console's session file cannot be read: what the system said.
    Session(ErrorKind),
    /// The session file's text is not a session's: the JSON error's category.
    NotASession(Category),
    /// The session file names no console, or a session that cannot be sent.
    SessionMalformed,
    /// The variable that names this user's folder is not set.
    NoFolder(&'static str),
}

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KeyFile(_) => f.write_str("the key file cannot be read as a key file"),
            Self::Secret(why) => write!(f, "the file that holds the secret key cannot be read: {why}"),
            Self::NotSignedIn => f.write_str("you are not signed in: run `sreg login`"),
            Self::Session(why) => write!(f, "the console session cannot be read: {why}"),
            Self::NotASession(_) | Self::SessionMalformed => f.write_str("the session file is not one `sreg login` wrote: run `sreg login` again"),
            Self::NoFolder(variable) => write!(f, "{variable} is not set, so this user's config folder is not known"),
        }
    }
}

/// Why a credential's file was not written.
#[derive(Debug)]
pub enum Unwritten {
    /// The key file cannot be written, or a new one names a file that exists: its own refusal.
    KeyFile(key_file::Refusal),
    /// The console's session cannot be kept or taken away: what the system said.
    Session(ErrorKind),
}

impl fmt::Display for Unwritten {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KeyFile(_) => f.write_str("the key file cannot be written, or it exists already"),
            Self::Session(why) => write!(f, "the console session cannot be kept in this user's config folder, or taken from it: {why}"),
        }
    }
}
