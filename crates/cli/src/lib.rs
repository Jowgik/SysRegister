//! The `sreg` command (ADR 0021) and the `jowgik` command whose verbs it holds for operators (ADR 0005 section 4).
//!
//! A developer's verbs sign in to the console by its device flow, order products and keys of the console, which signs them to the front,
//! and deploy a definitions file with the developer's own key. An operator's verbs make every command, claim and proof the portal or an
//! operator sends to the front, by the engine's own code: a command as `engine::command::Command::encode` stores it, its trigger signed
//! by `trigger::claim::Signer`, a proof as `trigger::claim::Claim` signs it over the hashes of `contract::wire`. No caller holds a second
//! copy of the encoding, the hashing or the compiler. Each verb gives one JSON value; a failure is a `Failure` with its code.

pub mod args;
pub mod console;
pub mod credential;
pub mod deploy;
mod ending;
mod failure_words;
pub mod http;
pub mod key;
mod key_file_cli;
mod key_file_refused;
mod running;
mod running_developer;
mod signs;
pub mod terminal;
pub mod unplaced;
pub mod verify;

pub use ending::end;
pub use running::run;
pub use running_developer::sreg;

use contract::refusal::Refusal;
use credential::{Unread, Unwritten};
use http::unanswered::{Illegible, Refusing, Unreached};
use serde_json::Value;
use std::io::ErrorKind;
use terminal::Terminal;
use unplaced::Unplaced;

/// Why the command made nothing.
#[derive(Debug)]
pub enum Failure {
    /// The engine or the front's wire form refused what was asked, with its own code.
    Refused(Refusal),
    /// The arguments are not those of a command, or a variable one is read from is not set.
    Usage,
    /// A credential's file (a key file, a secret key, the console's session) cannot be read, or is not one.
    KeyFileUnread(Unread),
    /// A credential's file cannot be written, or a new one names a file that exists.
    KeyFileUnwritten(Unwritten),
    /// The command's stdin cannot be read, or its stderr written.
    InputUnread(Terminal),
    /// The key has no place on the wall it is to sign on.
    KeyWallUnknown(Unplaced),
    /// A platform proof needs the key placed on exactly one wall, the platform wall.
    KeyWallUnnamed,
    /// A server, the front or the console, cannot be reached at its address, or the exchange with it failed.
    FrontUnreached(Unreached),
    /// A server's reply is no HTTP reply carrying the JSON its route answers.
    FrontReplyUnread(Illegible),
    /// A server refused the request: its reply, with its own code or word.
    FrontRefused(Refusing),
    /// The definitions file cannot be read: what the system said.
    DefinitionsUnread(ErrorKind),
    /// The deploy applied acts and then the engine refused one: the answer's refusal, with the engine's code, its words and each unit that
    /// breaks it.
    DeployRefused(Value),
    /// The deploy asked for acts after as many calls as it makes: it is run again to finish.
    DeployUnfinished,
    /// A file `verify` names (the sealer's key, a head, a history, a declaring act) cannot be read: what the system said.
    VerifyFileUnread(ErrorKind),
    /// The history `verify chain` reads holds no block of the wall, so no chain can be walked: the history's format.
    HistoryWithoutChain(i64),
}

base::coded! {
    Failure passes [Refused = 1]
    carries [
        KeyFileUnread = base::Code::KeyFileUnread,
        KeyFileUnwritten = base::Code::KeyFileUnwritten,
        InputUnread = base::Code::InputUnread,
        KeyWallUnknown = base::Code::KeyWallUnknown,
        FrontUnreached = base::Code::FrontUnreached,
        FrontReplyUnread = base::Code::FrontReplyUnread,
        FrontRefused = base::Code::FrontRefused,
        DefinitionsUnread = base::Code::DefinitionsUnread,
        DeployRefused = base::Code::DeployRefused,
        VerifyFileUnread = base::Code::VerifyFileUnread,
        HistoryWithoutChain = base::Code::HistoryWithoutChain,
    ]
    Usage = base::Code::Usage,
    KeyWallUnnamed = base::Code::KeyWallUnnamed,
    DeployUnfinished = base::Code::DeployUnfinished,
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
