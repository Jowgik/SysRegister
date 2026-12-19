//! Holds the latest version of a name with its standing.

use crate::kind_rules::kinds::held::Held;
use crate::kind_rules::kinds::standing::Standing;

/// The latest version of a name and its standing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub(super) held: Held,
    pub(super) standing: Standing,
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
