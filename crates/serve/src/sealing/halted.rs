//! Why the sealer's binary stopped.

use super::Own;
use crate::Stopped;
use engine::refusal::Refusal as EngineRefusal;
use sealer::s3::Unconfigured;

/// Why the sealer's binary stopped, each cause its own case.
#[derive(Debug)]
pub enum Halted {
    /// A setting of the sealer's own is not set.
    Unset(Own),
    /// A setting of the sealer's own is set to nothing.
    Empty(Own),
    /// A setting the front shares (the databases) is not set, not text or set to nothing.
    Shared(Stopped),
    /// A setting of the sealer's own is not a whole number.
    NotANumber(Own, std::num::ParseIntError),
    /// The source a setting names cannot be read.
    Unreadable(Own, std::io::Error),
    /// The source a setting names does not hold a seed's 32 bytes: the number read, at most 33 from the standard input.
    NotASeed(Own, usize),
    /// The runtime could not be built.
    Runtime(std::io::Error),
    /// The engine refused a connection.
    Engine(EngineRefusal),
    /// The head store is not configured, or refused to connect.
    HeadStore(Unconfigured),
    /// A line to the host (`Told`) could not be written on the standard output: the host no longer reads what the sealer tells it.
    Told(std::io::Error),
    /// The error stream did not take a line named on it (`error_stream::named`).
    ErrorStream(std::io::ErrorKind),
}
