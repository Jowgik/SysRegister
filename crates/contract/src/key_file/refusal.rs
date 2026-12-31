//! Is why a key file was not read, written or used.

use crate::refusal::Refusal as FrontRefusal;
use serde_json::error::Category;
use std::io::ErrorKind;

/// Why a key file was not read, written or used.
#[derive(Debug)]
pub enum Refusal {
    /// The key file cannot be read: the system's error.
    Unread(ErrorKind),
    /// The file's text is not a key file's: the JSON error's category, since the error's own text may hold what the file holds.
    NotAKeyFile(Category),
    /// The secret or the public key the file holds is not base64. The decoder's error is not carried: it names a byte of the key.
    KeyNotBase64,
    /// The key file's text could not be made: the JSON error's category.
    Unmade(Category),
    /// The key file cannot be written, or a new one names a file that exists: the system's error.
    Unwritten(ErrorKind),
    /// The key file holds no place for this wall: the key was not founded, begun or placed on it.
    WallUnknown,
    /// The key is placed on no wall or on more than one, where exactly one is needed (the portal's key, on the platform wall).
    NotOneWall,
    /// The front refused an id, a secret or a key the file holds, with its own code.
    Refused(FrontRefusal),
}

impl Refusal {
    /// The front's refusal of what the file holds, with its own code.
    pub(super) fn refused<T>(refusal: T) -> Self
    where
        FrontRefusal: From<T>,
    {
        Self::Refused(FrontRefusal::from(refusal))
    }
}
