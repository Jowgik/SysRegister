//! Where a move stands.

use super::step::StepAnswer;

/// Where a move stands: ready to be signed, or waiting for the sealer to sign the project's declaring act.
#[derive(Debug)]
pub enum Moving {
    /// The step that moves the wall.
    Ready(Box<StepAnswer>),
    /// The sealer has not signed the block of the project's declaring act yet.
    Sealing,
}
