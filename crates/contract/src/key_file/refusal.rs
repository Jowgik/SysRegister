//! Is why a key file was not read, written or used.

use crate::refusal::Refusal as FrontRefusal;

/// Why a key file was not read, written or used.
#[derive(Debug)]
pub enum Refusal {
    /// The key file cannot be read, or is not a key file.
    Unread,
    /// The key file cannot be written, or a new one names a file that exists.
    Unwritten,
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
