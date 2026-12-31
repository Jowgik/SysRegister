//! Gives the key file's refusal as the command's failure.

use crate::Failure;
use crate::credential::{Unread, Unwritten};
use crate::unplaced::Unplaced;
use contract::key_file;

impl From<key_file::Refusal> for Failure {
    /// The key file's refusal as the command's failure, each with its own code.
    fn from(refusal: key_file::Refusal) -> Self {
        match refusal {
            unread @ (key_file::Refusal::Unread(_) | key_file::Refusal::NotAKeyFile(_) | key_file::Refusal::KeyNotBase64) => Self::KeyFileUnread(Unread::KeyFile(unread)),
            unwritten @ (key_file::Refusal::Unmade(_) | key_file::Refusal::Unwritten(_)) => Self::KeyFileUnwritten(Unwritten::KeyFile(unwritten)),
            key_file::Refusal::WallUnknown => Self::KeyWallUnknown(Unplaced::KeyFile),
            key_file::Refusal::NotOneWall => Self::KeyWallUnnamed,
            key_file::Refusal::Refused(refusal) => Self::Refused(refusal),
        }
    }
}
