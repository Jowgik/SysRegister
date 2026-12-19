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
    /// A setting the front shares (the databases) is not set, or not text.
    Shared(Stopped),
    /// The interval is not a whole number of milliseconds.
    IntervalNotANumber(std::num::ParseIntError),
    /// The seed's source cannot be read.
    SeedUnreadable(std::io::Error),
    /// The seed's source does not hold 32 bytes: the number read, at most 33 from the standard input.
    SeedNotThirtyTwoBytes(usize),
    /// The runtime could not be built.
    Runtime(std::io::Error),
    /// The engine refused a connection.
    Engine(EngineRefusal),
    /// The head store is not configured, or refused to connect.
    HeadStore(Unconfigured),
    /// A line to the host (`Told`) could not be written on the standard output: the host no longer reads what the sealer tells it.
    Told(std::io::Error),
}
