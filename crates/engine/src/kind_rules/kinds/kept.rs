//! Holds the latest version of a name with its standing.

use crate::kind_rules::kinds::held::Held;
use crate::kind_rules::kinds::standing::Standing;
use std::collections::BTreeSet;

/// The latest version of a name, its standing and the end an act gave the kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub(super) held: Held,
    pub(super) standing: Standing,
    /// When the kind ends, in microseconds (`Life`): none for a kind no act gave an end. A later version of the kind keeps it.
    pub(super) ends: Option<i64>,
    /// Every state marked final (settled) in any version of the kind so far: a later version may not add a step out of one.
    pub(super) closed: BTreeSet<String>,
}

impl Kept {
    /// Whether a unit may start or change under the version: a version a wall moved to, or one the act being written declares.
    pub(super) const fn usable(&self) -> bool {
        match self.standing {
            Standing::Declaring | Standing::Moved | Standing::Agent => true,
            Standing::Defined => false,
        }
    }
}
