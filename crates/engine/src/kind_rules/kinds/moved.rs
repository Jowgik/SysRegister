//! Takes a version a wall moves to.

use crate::kind_rules::kinds::held_kind::HeldKind;
use crate::kind_rules::kinds::kept::Kept;
use crate::kind_rules::kinds::standing::Standing;
use crate::kind_rules::kinds::wall_kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::row::Declaration;

impl WallKinds {
    /// These kinds with `row` in force, when a wall moves to it: any version above the one in force, or any version when the wall
    /// holds none of that kind yet, of the same class, with a body its class reads (founder-rulings.md, 2026-11-18: "may a wall
    /// move straight to any later version of a kind, checked against that version? Yes or no?", "if all of the versions are expand
    /// only, then moving directly to v3 is ok"). A wall holds a version only by moving to it and never moves back, so each version
    /// a wall holds is above the one before it. `self` is left as it was.
    ///
    /// # Errors
    /// `BodyMalformed`, `VersionRepeated` for a version at or below the one in force, `ClassChanged` for another class than the
    /// kind's.
    pub fn moved<M>(&self, row: &Declaration<M>) -> Result<Self, Rule> {
        let held = row.held().clone();
        match self.in_force(row.name()) {
            Some(was) if was.class() != held.class() => return Err(Rule::ClassChanged),
            Some(was) if row.version() <= was.version() => return Err(Rule::VersionRepeated),
            Some(_) | None => {}
        }
        let project = self.project_after(row)?;
        let mut in_force = self.in_force.clone();
        let _kept = in_force.insert(row.name().to_owned(), Kept { held, standing: Standing::Moved });
        Ok(Self { wall: self.wall, project, in_force })
    }
}
