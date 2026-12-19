//! Why the front's binary stopped.

use crate::setting::Setting;
use contract::refusal::Refusal;

/// Why the front's binary stopped, each cause its own case.
#[derive(Debug)]
pub enum Stopped {
    /// A setting is not set, or not text.
    Unset(Setting, std::env::VarError),
    /// `SREG_DATABASE_LIMIT` is not a whole number of bytes.
    LimitInvalid,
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
}
