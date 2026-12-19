//! The `jowgik` command (ADR 0005 section 4): every command, claim and proof a developer or the portal sends to the front, made by
//! the engine's own code: a command as `engine::command::Command::encode` stores it, its trigger signed by `trigger::claim::Signer`,
//! a proof as `trigger::claim::Claim` signs it over the hashes of `contract::wire`. No caller holds a second copy of the encoding or
//! the hashing. Each command makes bytes and touches no network: it prints one JSON value, and the caller posts it to the front.
//! A failure is a `Failure` with its code.

pub mod args;
pub mod deploy;
mod failure_words;
pub mod http;
pub mod key;
mod key_file_cli;
mod key_file_refused;
mod running;
pub mod verify;

pub use running::run;

use contract::refusal::Refusal;
use serde_json::Value;

/// Why the command made nothing.
#[derive(Debug)]
pub enum Failure {
    /// The engine or the front's wire form refused what was asked, with its own code.
    Refused(Refusal),
    /// The arguments are not those of a command.
    Usage,
    /// The key file cannot be read, or is not a key file.
    KeyFileUnread,
    /// The key file cannot be written, or a new one names a file that exists.
    KeyFileUnwritten,
    /// The body on stdin cannot be read.
    InputUnread,
    /// The key file holds no place for this wall: the key was not founded, begun or placed on it.
    KeyWallUnknown,
    /// A platform proof needs the key placed on exactly one wall, the platform wall.
    KeyWallUnnamed,
    /// The front cannot be reached at the address named, or the request cannot be sent to it.
    FrontUnreached,
    /// The front's reply is no HTTP reply carrying the JSON its route answers.
    FrontReplyUnread,
    /// The front refused the request: its reply, with its own code.
    FrontRefused(Value),
    /// The definitions file cannot be read.
    DefinitionsUnread,
    /// The deploy applied acts and then the engine refused one: the answer's refusal, with the engine's code and each unit that breaks it.
    DeployRefused(Value),
    /// The deploy asked for acts after as many calls as it makes: it is run again to finish.
    DeployUnfinished,
    /// A file `verify` names (the sealer's key, a head, a history, a declaring act) cannot be read.
    VerifyFileUnread,
    /// The history `verify chain` reads holds no block of the wall, so no chain can be walked: the history's format.
    HistoryWithoutChain(i64),
}

base::coded! {
    Failure passes [Refused = 1]
    carries [FrontRefused = "JG1609", DeployRefused = "JG1611", HistoryWithoutChain = "JG1614"]
    Usage = "JG1600",
    KeyFileUnread = "JG1601",
    KeyFileUnwritten = "JG1602",
    InputUnread = "JG1604",
    KeyWallUnknown = "JG1605",
    KeyWallUnnamed = "JG1606",
    FrontUnreached = "JG1607",
    FrontReplyUnread = "JG1608",
    DefinitionsUnread = "JG1610",
    DeployUnfinished = "JG1612",
    VerifyFileUnread = "JG1613",
}

impl Failure {
    /// The refusal of the engine or the front's wire form, with its own code.
    pub(crate) fn refused<T>(refusal: T) -> Self
    where
        Refusal: From<T>,
    {
        Self::Refused(Refusal::from(refusal))
    }
}
