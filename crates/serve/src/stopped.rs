//! Why the front's binary stopped.

use crate::setting::Setting;
use contract::refusal::Refusal;

/// Why the front's binary stopped, each cause its own case.
#[derive(Debug)]
pub enum Stopped {
    /// A setting is not set, or not text.
    Unset(Setting, std::env::VarError),
    /// A setting is set to nothing.
    Empty(Setting),
    /// A setting is not a whole number: of bytes, or of one connection or more.
    NotANumber(Setting, std::num::ParseIntError),
    /// A setting is no limit of requests a second: not a whole number of one or more.
    NotARequestLimit(Setting, std::num::ParseIntError),
    /// A setting is no public key: not base64, or not the bytes of a key.
    NotAKey(Setting, Refusal),
    /// The runtime could not be built.
    Runtime(std::io::Error),
    /// The front could not start.
    Start(Refusal),
    /// The address could not be bound.
    Bind(std::io::Error),
    /// The bound address could not be read.
    Address(std::io::Error),
    /// The head store the writers resume against is not configured, or refused to connect.
    HeadStore(sealer::s3::Unconfigured),
    /// The standard output did not take the address the front listens on.
    Untold(std::io::Error),
    /// The error stream did not take a line named on it (`error_stream::named`).
    ErrorStream(std::io::ErrorKind),
}
