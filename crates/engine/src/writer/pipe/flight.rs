//! A batch sent and not yet answered.

use super::ended::Ended;
use super::marked::Marked;
use crate::outcome::Outcome;
use crate::sheet::Sheet;
use crate::writer::{Pending, Snap};
use std::sync::Arc;

/// A batch sent and not yet answered: the commands of it and what the decider's state was before them.
#[derive(Debug)]
pub struct Flight {
    pub(super) id: u64,
    pub(super) commands: Vec<Pending>,
    pub(super) outcomes: Vec<Outcome>,
    pub(super) snap: Snap,
    pub(super) sheet: Arc<Sheet>,
    pub(super) marks: Marked,
    pub(super) finished: Ended,
}
