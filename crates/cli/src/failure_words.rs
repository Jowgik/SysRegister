//! Says a failure in words.

use crate::{Failure, args};

impl Failure {
    /// The failure in words.
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Self::Refused(refusal) => format!("{refusal:?}"),
            Self::Usage => args::usage(),
            Self::KeyFileUnread => String::from("the key file cannot be read as a key file"),
            Self::KeyFileUnwritten => String::from("the key file cannot be written, or it exists already"),
            Self::InputUnread => String::from("the body on stdin cannot be read"),
            Self::KeyWallUnknown => String::from("the key is not placed on this wall: found the wall with it, begin it there, or place it"),
            Self::KeyWallUnnamed => String::from("a platform proof needs a key placed on exactly one wall, the platform wall"),
            Self::FrontUnreached => String::from("the front cannot be reached at the address named by --front (http://host:port)"),
            Self::FrontReplyUnread => String::from("the front's reply is not the JSON its route answers"),
            Self::FrontRefused(reply) => format!("the front refused: {reply}"),
            Self::DefinitionsUnread => String::from("the definitions file cannot be read"),
            Self::DeployRefused(refused) => format!("the engine refused an act of the deploy: {refused}"),
            Self::DeployUnfinished => String::from("the deploy asked for more acts after its last call: run it again to finish"),
            Self::VerifyFileUnread => String::from("a file verify names cannot be read"),
            Self::HistoryWithoutChain(format) => format!("the history is an export of format {format}, which holds no block of the wall: no chain can be walked"),
        }
    }
}
