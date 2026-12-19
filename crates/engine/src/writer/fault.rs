//! A batch that failed, as the writer holds it until it recovers.

use super::message::Pending;
use super::snap::Snap;
use crate::refusal::Refusal;

/// A batch that was not sent because a command of it failed in the engine, with the writer's state before it.
#[derive(Debug)]
pub struct Fault {
    pub(super) failure: Failed,
    pub(super) commands: Vec<Pending>,
    pub(super) snap: Snap,
}

/// Whether a batch failed in the engine while the batches before it end: the writer holds one of these two cases, never an absence.
#[derive(Debug)]
pub enum Faulted {
    /// No batch failed in the engine since the last recovery.
    Clear,
    /// This batch failed in the engine and was not sent.
    Fault(Box<Fault>),
}

/// Why a batch was not sent: a command failed in the engine, or the database refused the batch's statement.
#[derive(Debug)]
pub enum Failed {
    /// The command at this place in the batch failed, with this failure.
    Command(usize, Refusal),
    /// The batch failed where no command is known to be the cause: the database refused its sheet, or the engine failed reading
    /// its time, beginning its sheet or sealing it. Its commands are decided again one to a batch (`solo`), so a failure that
    /// stays is the answer of each.
    Batch(Refusal),
}
