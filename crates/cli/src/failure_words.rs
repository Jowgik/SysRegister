//! Says a failure in words.

use crate::{Failure, args};

impl Failure {
    /// The failure in words.
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Self::Refused(refusal) => format!("{refusal:?}"),
            Self::Usage => args::usage(),
            Self::KeyFileUnread(why) => why.to_string(),
            Self::KeyFileUnwritten(why) => why.to_string(),
            Self::InputUnread(why) => why.to_string(),
            Self::KeyWallUnknown(why) => why.to_string(),
            Self::KeyWallUnnamed => String::from("a platform proof needs a key placed on exactly one wall, the platform wall"),
            Self::FrontUnreached(why) => format!("the {} cannot be reached at its address: {}", why.served, why.broken),
            Self::FrontReplyUnread(why) => why.to_string(),
            Self::FrontRefused(why) => format!("the {} refused: {}", why.served, why.reply),
            Self::DefinitionsUnread(why) => format!("the definitions file cannot be read: {why}"),
            Self::DeployRefused(refused) => format!("the engine refused an act of the deploy: {refused}"),
            Self::DeployUnfinished => String::from("the deploy asked for more acts after its last call: run it again to finish"),
            Self::VerifyFileUnread(why) => format!("a file verify names cannot be read: {why}"),
            Self::HistoryWithoutChain(format) => format!("the history is an export of format {format}, which holds no block of the wall: no chain can be walked"),
        }
    }
}
