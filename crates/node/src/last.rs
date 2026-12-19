//! What the engine read of a node's last version.

use crate::fact::Checked;
use crate::state::State;
use base::fact::Fact;
use base::mark::Read;

/// What the engine read of a node's last version: none yet, or the version held to its chain. Absence is a case, not a
/// version 0. A version read back (`VersionRow::stored`) is no last version until `State::assemble` holds it to its chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Last {
    /// The node has no version: the next is version 1.
    Never,
    /// The node's last version, made by `State::following` or held to its chain by `State::assemble`, as the engine keeps it
    /// once written (`base::mark::Read`).
    Was(State<Fact, Read>),
}

impl<F: Checked, M> State<F, M> {
    /// This version as the last one, for the version after it.
    #[must_use]
    pub fn last(&self) -> Last {
        Last::Was(self.stored_form())
    }
}
