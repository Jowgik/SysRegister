//! What the decider waited for and got.

use super::done::Done;

/// What the decider waited for and got.
#[derive(Debug)]
pub enum Woken {
    /// A writer task's report of a batch.
    Done(Done),
    /// A writer task ended while the pipe holds it, so the batch it had is never reported: the wall's writer stops on it.
    Lost,
    /// A command, or none when every caller is gone.
    Command(Option<crate::writer::Envelope>),
}
