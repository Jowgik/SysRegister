//! The answers a writer holds until it gives them.

use crate::outcome::Outcome;
use crate::refusal::Refusal;
use std::collections::VecDeque;
use tokio::sync::oneshot;

/// A command's outcome and the caller waiting for it.
#[derive(Debug)]
pub struct Heard {
    /// What the command came to.
    pub(super) outcome: Result<Outcome, Refusal>,
    /// Where it goes.
    pub(super) answer: oneshot::Sender<Result<Outcome, Refusal>>,
}

/// A `Due` order's answer, waiting for the outcomes of the acts it started, in order: a command of its batch that is decided again
/// answers later.
#[derive(Debug)]
pub struct Collecting {
    /// The outcomes not yet heard, in order.
    pub(super) heard: VecDeque<oneshot::Receiver<Result<Outcome, Refusal>>>,
    /// The outcomes heard so far.
    pub(super) outcomes: Vec<Outcome>,
    /// Where the answer goes.
    pub(super) answer: oneshot::Sender<Result<Vec<Outcome>, Refusal>>,
}

/// How many answers had nobody waiting for them: a count, or past what a count holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unheard {
    /// So many.
    Counted(u64),
    /// More than a `u64` counts.
    Beyond,
}
