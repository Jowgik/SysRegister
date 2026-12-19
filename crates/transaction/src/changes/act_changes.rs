//! What the changes of one applied act are.

use crate::ceiling::Within;
use base::fact::Facts;
use record::path::Path;

/// The changes of one applied act: its paths numbered from 1, the facts its transaction states, and the counts the ceilings held.
/// Made only by `Counted::changes`, or by `Changes::of`, which counts first.
#[derive(Debug, Clone)]
pub struct Changes {
    pub(super) paths: Vec<Path>,
    pub(super) facts: Facts,
    pub(super) within: Within,
}

impl Changes {
    /// The counts the ceilings held.
    #[must_use]
    pub fn within(&self) -> Within {
        self.within.clone()
    }

    /// The numbered paths and the facts, taken by the transaction they make.
    pub(crate) fn into_parts(self) -> (Vec<Path>, Facts) {
        (self.paths, self.facts)
    }
}
