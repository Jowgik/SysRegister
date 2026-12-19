//! Gives the key file's refusal as the command's failure.

use crate::Failure;
use contract::key_file;

impl From<key_file::Refusal> for Failure {
    /// The key file's refusal as the command's failure, each with its own code.
    fn from(refusal: key_file::Refusal) -> Self {
        match refusal {
            key_file::Refusal::Unread => Self::KeyFileUnread,
            key_file::Refusal::Unwritten => Self::KeyFileUnwritten,
            key_file::Refusal::WallUnknown => Self::KeyWallUnknown,
            key_file::Refusal::NotOneWall => Self::KeyWallUnnamed,
            key_file::Refusal::Refused(refusal) => Self::Refused(refusal),
        }
    }
}
