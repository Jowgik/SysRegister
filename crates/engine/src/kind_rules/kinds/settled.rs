//! Settles the kinds of a wall once the act that carried a version is written.

use crate::kind_rules::kinds::kept::Kept;
use crate::kind_rules::kinds::standing::Standing;
use crate::kind_rules::kinds::wall_kinds::WallKinds;

impl Kept {
    /// The version once the act that carried it is written: a declaration becomes a definition, a move stays.
    fn settled(&self) -> Self {
        let standing = match self.standing {
            Standing::Declaring | Standing::Defined => Standing::Defined,
            Standing::Moved => Standing::Moved,
            Standing::Agent => Standing::Agent,
        };
        Self { held: self.held.clone(), standing, ends: self.ends, closed: self.closed.clone() }
    }
}

impl WallKinds {
    /// These kinds once the act that carries a version is written: a version the wall declared is a definition, so no unit starts under
    /// it; a version the wall moved to stays usable, also when the wall declared an earlier version of its name. The version each name
    /// holds stays, so the next version a project declares is numbered after it.
    #[must_use]
    pub fn settled(&self) -> Self {
        let in_force = self.in_force.iter().map(|(name, kept)| (name.clone(), kept.settled())).collect();
        Self { wall: self.wall, project: self.project.clone(), in_force }
    }
}
