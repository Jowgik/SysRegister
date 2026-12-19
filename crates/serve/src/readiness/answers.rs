//! The writer's two answers to a command sent twice.

use engine::outcome::Outcome as Answered;

/// The writer's two answers to the command check 4 sent twice.
#[derive(Debug)]
pub struct Answers {
    pub(super) first: Answered,
    pub(super) second: Answered,
}
